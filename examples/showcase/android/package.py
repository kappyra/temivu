"""Package the Temivu Android showcase using the Android SDK and Rust.

Builds the native library for every supported ABI, compiles the Java IME
bridge (``java/``) with ``javac`` and ``d8`` into ``classes.dex``, and signs an
APK that contains both.
"""
import argparse
import os
from pathlib import Path
import platform
import shutil
import sys
import tempfile
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from notices import ROOT, collect_notices, run

TARGETS = {
    "aarch64-linux-android": "arm64-v8a",
    "x86_64-linux-android": "x86_64",
}
FEATURES = ["--locked", "--features", "android-showcase"]
JAVA_SOURCE = Path(__file__).with_name("java")
JAVA_RELEASE = os.environ.get("JAVA_RELEASE", "11")
MIN_SDK = 26


def first_env(*names):
    for name in names:
        value = os.environ.get(name)
        if value:
            return Path(value).expanduser()
    return None


def version_key(name):
    return tuple(int(part) for part in name.split(".") if part.isdigit())


def find_sdk():
    explicit = first_env("ANDROID_HOME", "ANDROID_SDK_ROOT")
    if explicit:
        if not (explicit / "platforms").is_dir():
            raise SystemExit(f"Android SDK at {explicit} has no platforms/ directory.")
        return explicit
    for candidate in (
        Path.home() / "Library/Android/sdk",
        Path.home() / "Android/Sdk",
        Path("/opt/android-sdk"),
    ):
        if (candidate / "platforms").is_dir():
            return candidate
    raise SystemExit("Android SDK not found; set ANDROID_HOME (or ANDROID_SDK_ROOT).")


def find_jdk():
    explicit = first_env("JAVA_HOME", "JDK_HOME")
    if explicit:
        if not (explicit / "bin/javac").is_file():
            raise SystemExit(f"JDK at {explicit} has no bin/javac.")
        return explicit
    # Prefer known full JDKs (Android Studio ships one) over a bare `javac` on
    # PATH: on macOS /usr/bin/javac is only a stub that may wait for a JDK
    # installation prompt instead of compiling.
    for candidate in (
        Path("/Applications/Android Studio.app/Contents/jbr/Contents/Home"),
        Path.home() / "Applications/Android Studio.app/Contents/jbr/Contents/Home",
        Path.home() / "android-studio/jbr",
        Path("/opt/android-studio/jbr"),
        Path.home() / ".local/share/JetBrains/Toolbox/apps/AndroidStudio/ch-0/current/jbr",
    ):
        if (candidate / "bin/javac").is_file():
            return candidate
    javac = shutil.which("javac")
    if javac:
        return Path(javac).resolve().parent.parent
    raise SystemExit("JDK not found; set JAVA_HOME or install Android Studio (bundled JDK).")


def find_platform(sdk):
    platforms = sdk / "platforms"
    explicit = os.environ.get("ANDROID_PLATFORM")
    if explicit:
        jar = platforms / explicit / "android.jar"
        if not jar.is_file():
            raise SystemExit(f"Android platform {explicit} not found under {platforms}.")
        return jar
    candidates = [
        path for path in platforms.glob("android-*") if (path / "android.jar").is_file()
    ]
    if not candidates:
        raise SystemExit(f"No Android platform with android.jar found under {platforms}.")
    candidates.sort(key=lambda path: version_key(path.name.removeprefix("android-")))
    return candidates[-1] / "android.jar"


def find_build_tools(sdk):
    root = sdk / "build-tools"
    required = ("aapt2", "d8", "zipalign", "apksigner")
    explicit = os.environ.get("ANDROID_BUILD_TOOLS")
    if explicit:
        tools = root / explicit
        missing = [name for name in required if not (tools / name).exists()]
        if missing:
            raise SystemExit(f"Build tools {explicit} is missing: {', '.join(missing)}.")
        return tools
    candidates = [
        path
        for path in root.iterdir()
        if path.is_dir() and all((path / name).exists() for name in required)
    ]
    if not candidates:
        raise SystemExit(f"No usable Android build-tools found under {root}.")
    candidates.sort(key=lambda path: version_key(path.name))
    return candidates[-1]


def host_ndk_tags():
    if platform.system() == "Darwin":
        return ["darwin-arm64", "darwin-x86_64"]
    if platform.system() == "Linux":
        return ["linux-x86_64", "linux-aarch64"]
    return []


def ndk_toolchain(ndk):
    """Returns the LLVM bin directory of an NDK, or None if it cannot build both ABIs."""
    for tag in host_ndk_tags():
        llvm = ndk / "toolchains/llvm/prebuilt" / tag / "bin"
        needed = (
            "aarch64-linux-android26-clang",
            "x86_64-linux-android26-clang",
            "llvm-ar",
            "llvm-strip",
        )
        if all((llvm / name).is_file() for name in needed):
            return llvm
    return None


def find_ndk(sdk):
    explicit = first_env("ANDROID_NDK_HOME", "ANDROID_NDK_ROOT")
    if explicit:
        llvm = ndk_toolchain(explicit)
        if llvm is None:
            raise SystemExit(
                f"NDK at {explicit} has no usable LLVM toolchain for this host; "
                "check the install or point ANDROID_NDK_HOME at a complete NDK."
            )
        return explicit, llvm
    root = sdk / "ndk"
    candidates = []
    if root.is_dir():
        for child in root.iterdir():
            if child.is_dir() and ndk_toolchain(child) is not None:
                candidates.append((version_key(child.name), child))
    if not candidates:
        raise SystemExit("No usable Android NDK found; set ANDROID_NDK_HOME.")
    candidates.sort(key=lambda item: item[0])
    ndk = candidates[-1][1]
    return ndk, ndk_toolchain(ndk)


def tool_env(jdk):
    """Environment for SDK tools that are shell wrappers around a JDK."""
    env = dict(os.environ)
    env["JAVA_HOME"] = str(jdk)
    env["PATH"] = str(jdk / "bin") + os.pathsep + env.get("PATH", "")
    return env


def build_dex(stage, jdk, tools, platform_jar):
    """Compiles the Java IME bridge and returns the resulting classes.dex."""
    classes = stage / "classes"
    dex = stage / "dex"
    classes.mkdir()
    dex.mkdir()
    sources = sorted(str(path) for path in JAVA_SOURCE.rglob("*.java"))
    if not sources:
        raise SystemExit(f"No Java sources found under {JAVA_SOURCE}.")
    env = tool_env(jdk)
    run(
        str(jdk / "bin/javac"),
        "--release",
        JAVA_RELEASE,
        "-encoding",
        "UTF-8",
        "-Xlint:all,-options",
        "-classpath",
        str(platform_jar),
        "-d",
        str(classes),
        *sources,
        env=env,
    )
    class_files = sorted(str(path) for path in classes.rglob("*.class"))
    run(
        str(tools / "d8"),
        "--release",
        "--min-api",
        str(MIN_SDK),
        "--lib",
        str(platform_jar),
        "--output",
        str(dex),
        *class_files,
        env=env,
    )
    dex_file = dex / "classes.dex"
    if not dex_file.is_file():
        raise SystemExit("d8 did not produce classes.dex.")
    return dex_file


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--keystore", type=Path, required=True)
    args = parser.parse_args()
    output = args.output.resolve()
    output.parent.mkdir(parents=True, exist_ok=True)

    sdk = find_sdk()
    jdk = find_jdk()
    ndk, llvm = find_ndk(sdk)
    tools = find_build_tools(sdk)
    platform_jar = find_platform(sdk)
    tool_commands = tool_env(jdk)
    print(f"SDK: {sdk}\nNDK: {ndk}\nJDK: {jdk}\nBuild tools: {tools}\nPlatform: {platform_jar.parent.name}")

    target_dir = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
    env = dict(os.environ, CARGO_TARGET_DIR=str(target_dir))
    for target in TARGETS:
        linker = str(llvm / f"{target}{MIN_SDK}-clang")
        env[f"CARGO_TARGET_{target.replace('-', '_').upper()}_LINKER"] = linker
        env[f"CC_{target.replace('-', '_')}"] = linker
        env[f"AR_{target.replace('-', '_')}"] = str(llvm / "llvm-ar")
    env["RUSTFLAGS"] = (
        env.get("RUSTFLAGS", "") + " -C link-arg=-Wl,-z,max-page-size=16384"
    ).strip()
    run(
        "cargo",
        "build",
        *FEATURES,
        "--example",
        "showcase_android",
        *(value for target in TARGETS for value in ("--target", target)),
        env=env,
    )

    with tempfile.TemporaryDirectory(dir=output.parent) as work:
        stage = Path(work)
        dex_file = build_dex(stage, jdk, tools, platform_jar)
        resource = stage / "res/drawable-nodpi"
        resource.mkdir(parents=True)
        shutil.copyfile(ROOT / "branding/temivu-mark-512.png", resource / "temivu.png")
        notices = stage / "assets/licenses"
        notices.mkdir(parents=True)
        collect_notices(notices, TARGETS, "android-showcase")
        ndk_notices = notices / "android-ndk"
        ndk_notices.mkdir()
        for name in ("NOTICE", "NOTICE.toolchain"):
            shutil.copyfile(ndk / name, ndk_notices / name)
        compiled = stage / "resources.zip"
        unsigned = stage / "unsigned.apk"
        aligned = stage / "aligned.apk"
        run(tools / "aapt2", "compile", "--dir", stage / "res", "-o", compiled)
        run(
            tools / "aapt2",
            "link",
            "-I",
            platform_jar,
            "--manifest",
            Path(__file__).with_name("AndroidManifest.xml"),
            "-A",
            stage / "assets",
            "-o",
            unsigned,
            compiled,
        )
        with zipfile.ZipFile(unsigned, "a", compression=zipfile.ZIP_STORED) as apk:
            for target, abi in TARGETS.items():
                name = "libshowcase_android.so"
                lib = target_dir / target / "debug/examples" / name
                stripped = stage / name
                run(llvm / "llvm-strip", "--strip-unneeded", "-o", stripped, lib)
                apk.write(stripped, f"lib/{abi}/{name}")
        with zipfile.ZipFile(unsigned, "a", compression=zipfile.ZIP_DEFLATED) as apk:
            apk.write(dex_file, "classes.dex")
        run(tools / "zipalign", "-P", "16", "-f", "4", unsigned, aligned)
        run(
            tools / "apksigner",
            "sign",
            "--ks",
            args.keystore.resolve(),
            "--ks-key-alias",
            "androiddebugkey",
            "--ks-pass",
            "pass:android",
            "--key-pass",
            "pass:android",
            "--v4-signing-enabled",
            "false",
            "--out",
            output,
            aligned,
            env=tool_commands,
        )
    run(tools / "zipalign", "-c", "-P", "16", "4", output)
    run(tools / "apksigner", "verify", "--verbose", output, env=tool_commands)


if __name__ == "__main__":
    main()
