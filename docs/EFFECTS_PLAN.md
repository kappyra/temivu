# План эффектов Temivu (Fugu-режим)

Этот файл — постоянная памятка для длительной работы. При потере контекста
сначала прочитать его, затем `docs/GLASS.md`, `docs/SHEET.md`, `docs/EFFECTS.md`.

## Цель

Повторить в Temivu визуальный язык HarmonyOS 7 из видео и фотографий:

- анимация появления/исчезновения диалога (spring-масштаб из центра, fade, glass);
- редизайн bottom sheet как в share-sheet на фото;
- API «плавающего» эффекта для любых виджетов (строка ввода, pill-кнопки);
- API размытия верхней и нижней зон (в том числе при открытом меню);
- новый адаптивный тип glass, меняющий цвет от фона;
- исправление видимости границы/rim glass на тёмном и чёрном фоне;
- во время анимации появления glass не должно быть белой непрозрачной
  подложки: заливка/обводка/тень стартуют прозрачными, а live-glass и rim
  подключаются, когда поверхность уже почти сформирована (и уходят до
  схлопывания попапа — уточнено в итерации 2).

**Вне задачи:** верхний системный вырез/камера и элементы системной строки
состояния. Их не реализовывать и не рисовать в Showcase.

## Рабочее пространство

- Репозиторий: текущая рабочая папка Temivu, ветка `main` (база `50990cc`).
- Другую рабочую копию Temivu на компьютере не изменять.
- Видео-референс из задания (590x1280, 59.8 c, 28 fps); кадры при
  необходимости извлекаются заново.
- Ключевые моменты видео: диалог открывается 5.2–5.5 c, закрывается 6.1–6.6 c,
  снова открывается 6.7–6.9 c; login-sheet открывается 14.7–15.0 c,
  закрывается 17.2–17.8 c. На кадре 6.0 c диалог полупрозрачный — фон виден
  сквозь него.
- Фото-референсы: диалог поверх списка приложений; share bottom sheet с крупным
  заголовком «Chia sẻ», круглой кнопкой X справа сверху, белой карточкой внутри;
  country picker sheet с search-пилюлей, заголовком и круглыми кнопками.

## Принцип работы (Sakana Fugu / TRINITY / Conductor)

- Lead = координатор: декомпозирует запрос, выбирает специализированных
  агентов, задаёт роли Thinker / Worker / Verifier, перераспределяет задачи при
  сбоях.
- Thinker (read-only): анализирует визуал/код и уточняет API/риски.
- Worker (write): реализует ограниченный файловый участок, пишет тесты.
- Verifier (read-only): проверяет дифф, запускает тесты/сборку, ищет регрессии
  и несоответствия референсу.
- У каждого Worker свой непересекающийся write-scope; общие файлы
  (`src/lib.rs`, `src/effects.rs`, `examples/showcase.rs`,
  `examples/showcase/glass_demo.rs`, `tests/showcase.rs`, общие docs, README)
  правит только Lead после слияния API.
- После каждого этапа — проверка и при необходимости повторный запуск агента
  с уточнением (adaptive re-routing).

## Имена и публичные API

| Идея | Имя | API |
| --- | --- | --- |
| Адаптивный glass | **Opal** | `Glass::opal()`, `GlassMode::Opal` |
| Появление диалога | **Pearl** | `LiquidStyle::pearl()`, `SurfaceTransition::Pearl`; центрированный `Dialog` по умолчанию использует Pearl |
| Появление sheet | **Tide** | `LiquidStyle::tide()`, `Sheet` по умолчанию использует Tide |
| Плавающий эффект | **Buoyant** | `Buoyant` в `src/buoyant.rs` |
| Размытие краёв | **Veil** | `Veil` в `src/veil.rs` |
| Прозрачное появление стекла | **Clear glass entrance** | изменение `GlassTransition` (без белой вспышки) |

Старые четыре glass-материала (`Frost`, `Clear Frost`, `Soft Prism`, `Prism`)
обязаны продолжать работать без изменений внешнего вида.

## Задачи и файлы

### T0. План и координация (Lead)
- [x] Создан этот план.
- [x] Исследованы Sakana Fugu / TRINITY / Conductor.
- [x] Проанализированы видео и фото (см. выше).
- [x] Создать задачи на доске Team и назначить Worker/Verifier.
- [x] В конце собрать дифф, проверить и задокументировать.

### T1. Opal glass + видимость границы на тёмном фоне + прозрачное появление glass
**Worker: glass. Write-scope:** `src/glass.rs`,
`examples/showcase/backdrop_gl.rs`, `examples/showcase/backdrop_gl.frag`,
`tests/glass.rs`. **Не трогать** `src/liquid.rs`, `src/dialog.rs`,
`src/sheet.rs`, `src/lib.rs`, Showcase.

Что сделать:
- Добавить `GlassMode::Opal` и `Glass::opal()`.
  - Opal адаптивен к живому фону: по цвету/яркости размытого backdrop выбирает
    мягкий tint (светлый фон → светлый «перламутровый»/холодный оттенок,
    тёмный → глубокий цветной, цветной фон → гармоничный оттенок).
  - Для этого расширить GLSL-шейдер и uniform-ы рендерера (новый режим/флаг),
    не ломая Frost/Clear Frost/Soft Prism/Prism.
  - Для fallback без live renderer задать разумный статичный tint.
- Исправить border/rim на тёмном/чёрном фоне: контрастная внутренняя/внешняя
  линия, повышенная яркость rim для dark theme; не делать границу «толстой
  белой» — она должна читаться как стеклянная кромка. Добавить тест на
  повышение alpha/контраста.
- **Прозрачное появление glass:** изменить `GlassTransition` в `src/glass.rs`
  так, чтобы при включённом glass и доступном renderer:
  - `frame.fill`/stroke/shadow в начале перехода прозрачны (alpha 0), без
    белой карточки; к концу плавно доходят до обычного материала;
  - live-glass callback и rim подключаются, когда поверхность уже почти
    сформирована (~60% перехода), и уходят до схлопывания попапа в триггер
    (уточнено в итерации 2: без стеклянного пузыря/круга у dropdown);
  - без live renderer сохранялся текущий fallback (непрозрачная тема), чтобы
    контент не пропадал.
  Это глобально улучшает все overlay-виджеты (Dialog, Sheet, Popover, Toast).
- Тесты: `tests/glass.rs` — Opal mode/constructor, старые 4 режима, fallback,
  адаптивность (насколько возможно unit-тестом), rim на dark, прозрачный
  `GlassTransition` на ранней фазе (нет opaque fill при наличии renderer).

### T2. Pearl reveal для Dialog
**Worker: motion. Write-scope:** `src/liquid.rs`, `src/dialog.rs`,
`tests/dialog.rs`, `tests/liquid.rs`, `docs/MOTION.md` (если нужно).
**Зависит от:** нет (T1 не обязателен, но `GlassTransition` можно использовать
как есть). **Не трогать** `src/sheet.rs`, Showcase.

Что сделать:
- Добавить `SurfaceTransition::Pearl` и `LiquidStyle::pearl()` (spring, scale
  из центра, fade, corner-radius scale). Тайминг по видео: ~0.25–0.35 c,
  лёгкий overshoot/пружина, старт с масштаба ~0.2–0.25, содержимое
  масштабируется вместе с поверхностью (в отличие от Bloom, где контент почти
  не масштабируется).
- Центрированный `Dialog` без явного `.liquid(...)` использует Pearl; диалоги
  с `source`/`source_response` сохраняют Droplet. Явный `.liquid(...)`
  переопределяет.
- Проверить exit/снимок, focus/модальность, safe area, reduced motion.
- Обновить/добавить тесты в `tests/dialog.rs`, `tests/liquid.rs`: ранний кадр
  Pearl меньше итогового, контент масштабируется, закрытие работает, старые
  Bloom/Droplet не сломаны.
- Добавить `LiquidStyle::tide()` (для T3): `SurfaceTransition::Bloom` +
  bottom-travel slide + лёгкий scale 0.95→1, spring ~0.34 c, damping ~0.82.

### T3. Redesign Sheet (Tide)
**Worker: sheet. Write-scope:** `src/sheet.rs`, `tests/sheet.rs`,
`docs/SHEET.md`. **Зависит от T2** (нужен `LiquidStyle::tide()`; можно писать
код с расчётом на него, если T2 ещё в работе — сборка после слияния).
**Не трогать** `src/dialog.rs`, `src/liquid.rs`, Showcase.

Что сделать:
- На телефоне: sheet во всю ширину, прижат к низу, большие скругления только
  сверху (~28–32), без видимой ручки-drag; drag-to-dismiss сохранить (зона
  заголовка/верхняя полоса).
- Крупный заголовок слева (≈26–28, semibold), круглая floating close-кнопка
  справа сверху (~40–44, glass/полупрозрачная, X), доступное имя «Close».
- Описание под заголовком; контент без жёсткого разделителя, допускаются
  внутренние карточки (стиль share-sheet). Кнопка Close не должна уезжать вниз
  на touch-раскладке; старый нижний футер убрать/адаптировать.
- Сохранить: Escape, barrier-dismissible, `ui.close()`, фокус, max width,
  responsive desktop-вид, `dismiss_button(false)`, `frame(...)`.
- По умолчанию использовать Tide-переход; добавить `.motion(LiquidStyle)` для
  переопределения.
- Обновить `tests/sheet.rs`: новый layout, Close сверху, drag по зоне
  заголовка, старая проверка на четыре скруглённых угла и нижнюю кнопку
  меняется осознанно. `docs/SHEET.md` — описать новый вид и Tide.

### T4. Buoyant — API плавающего эффекта
**Worker: buoyant. Write-scope:** `src/buoyant.rs`, `tests/buoyant.rs`,
`docs/BUOYANT.md`. **Не трогать** `src/lib.rs`, `src/effects.rs`, другие
модули, Showcase.

Что сделать:
- Публичный `Buoyant<'a>` (имя можно уточнить, но зафиксировать в отчёте):
  оборачивает произвольный `FnOnce(&mut Ui)` в плавающую glass-поверхность:
  - опциональный `Glass` (по умолчанию `Glass::context(ctx)` или разумный
    fallback), опциональный `Vesper`/подсветка, радиус/pill, padding, тень;
  - `show(ui, content) -> InnerResponse<R>`; состояние анимации по stable id.
  - опциональный пружинный подъём (hover/press): scale/translate ~1–2 pt и
    усиление тени; reduced motion уважать; не перехватывать клики дочерних
    виджетов.
- Не переписывать `TextField`, `Button` и др. — только API + тесты/демо.
- Тесты: рендер фона/тени, callback glass при renderer, hover/press подъём,
  reduced motion, клики дочернего элемента работают.

### T5. Veil — API размытия верхней/нижней зоны
**Worker: veil. Write-scope:** `src/veil.rs`, `tests/veil.rs`, `docs/VEIL.md`.
**Не трогать** `src/lib.rs`, `src/glass.rs`, шейдеры, Showcase.

Что сделать:
- Публичный `Veil<'a>`/`VeilStyle`: верхняя и/или нижняя полоса размытия
  (высота, сила, мягкий край/градиент, в т.ч. поверх открытого меню —
  документировать порядок отрисовки/слои).
- Использовать существующий `GlassRenderer` через `Glass::paint`/callback
  (прозрачная рамка, нужный blur/tuning, без tint/rim), с fallback-градиентом
  при отсутствии renderer. Не менять шейдер без согласования с Lead/glass.
- API должно быть удобно вызвать для любого rect/viewport (top/bottom),
  работать в overlay-слое и не ломать clipping/ввод.
- Тесты: цвета/формы/области вызова, renderer callback, fallback, отсутствие
  паник на пустых/отрицательных размерах, меню не ломается.

### T6. Интеграция (Lead)
**Write-scope:** `src/lib.rs`, `src/effects.rs`, `README.md`, `docs/GLASS.md`,
`docs/EFFECTS.md`, `docs/FLOATING_SURFACES.md`, `examples/showcase.rs`,
`examples/showcase/glass_demo.rs`, `tests/showcase.rs`, `CHANGELOG.md`.
- Экспортировать `Buoyant`, `Veil`, `GlassMode::Opal`, `LiquidStyle::pearl/tide`.
- Showcase:
  - Glass studio: добавить Opal (5 типов), обновить подписи/тесты.
  - Dialog demo: центр — Pearl; source — Droplet; показать прозрачное появление.
  - Sheet demo: новый share-sheet-подобный контент (большой заголовок,
    внутренняя карточка, круглая Close).
  - Buoyant: демо-панель с плавающей строкой ввода/кнопками (не менять сами
    TextField/Button).
  - Veil: демо размытия верх/низ поверх прокручиваемого контента.
  - Не рисовать верхний системный вырез/камеру.
- Обновить `docs/GLASS.md` (5 материалов, Opal, border fix, clear entrance),
  `docs/EFFECTS.md` (Buoyant/Veil/Opal/Pearl/Tide), `docs/SHEET.md`,
  `README.md` (кратко), `CHANGELOG.md` (Unreleased).
- Прогнать `cargo fmt --check`, `cargo check --locked --all-features`,
  `cargo clippy --locked --all-targets --all-features -- -D warnings`,
  `cargo test --locked --features demo`, doc-tests.
- Визуальная проверка Showcase (скриншоты): Glass studio (Opal), dialog Pearl,
  sheet, Buoyant, Veil.

### T7. Verifier (read-only)
- Проверить дифф на регрессии/несоответствие референсу, особенно:
  верхний системный вырез/камера отсутствует; старые 4 glass не сломаны; прозрачное появление
  glass не ломает fallback без renderer; тесты покрывают новые API.
- Запустить тесты/линтер; проверить секреты/персональные данные/метаданные
  перед коммитом (не коммитить чужие/локальные пути).
- Отчёт Lead; при провале — adaptive re-routing: перезапуск нужного Worker с
  точным описанием.

## Критерии готовности (итог)

- [x] Opal glass адаптивно меняет tint от фона; 5-й пресет в Glass studio.
- [x] Граница/rim glass читается на белом, тёмном и чёрном фоне.
- [x] При появлении/исчезновении glass-виджетов нет белой вспышки: фон
      прозрачный; live-glass и rim подключаются, когда поверхность почти
      сформирована, и уходят до схлопывания попапа (fallback сохранён).
- [x] Dialog (centered) открывается Pearl-анимацией как на видео; source
      dialogs не сломаны.
- [x] Sheet выглядит как share-sheet на фото; drag/Escape/focus/Close работают.
- [x] `Buoyant` API доступен и протестирован; существующие виджеты не
      переписаны.
- [x] `Veil` API доступен и протестирован; работает с renderer и fallback,
      не ломает меню.
- [x] Все тесты/линтер/доктесты зелёные; Showcase обновлён; верхний
      системный вырез/камера нигде не реализованы.
- [x] Итоговый отчёт с перечнем API, файлов и проверок.
- [x] Dropdown/popover не показывает стеклянный круг/пузырь при open/close;
      live-glass и rim гаснут вместе с поверхностью (итерация 2).
- [x] Opal выглядит как frosted-стекло нижнего меню: тяжёлый blur,
      десатурация, тёмная/светлая адаптация, отдельный Bottom bar sample.
- [x] Android Showcase принимает не-латинский ввод через IME-мост;
      APK собирается с `classes.dex`, проверено на эмуляторе (русский).

## Журнал

- 2026-12-29: план создан; Thinker-агенты (`thinker-visual`, `thinker-code`)
  остановлены по просьбе пользователя; оба подтвердили понимание задачи и
  исключение верхнего системного выреза/камеры. Ожидается продолжение с
  Worker-агентами.
- 2026-12-29: Worker-агенты (`worker-glass`, `worker-motion`, `worker-buoyant`,
  `worker-veil`, `worker-sheet`) завершили T1–T5; Lead интегрировал Opal в
  Glass studio, добавил Buoyant/Veil в Showcase и обновил документацию.
- 2026-12-29: Verifier не нашёл блокеров; исправлены замечания: план очищен
  от локальных путей и упоминаний выреза, устаревшие описания Droplet
  обновлены, Sheet снова учитывает `LiquidStyle::set_context_default`,
  добавлен тест приоритета motion, Showcase sheet получил внутреннюю карточку,
  документация Pearl для Sheet исправлена.
- 2026-12-29 (по отзыву пользователя): Opal переработан в чистое адаптивное
  стекло без фиксированной лавандовой палитры — перламутр на светлом, navy на
  тёмном, собственный цвет фона на цветном; `--opal` открывает Showcase сразу
  на Opal. Тёмный rim добавлен и оверлейным стеклянным поверхностям.

## Итерация 2: dropdown, frosted Opal, Android IME (2026-12-29)

Отзыв пользователя по новому видео: (1) на Android в текстовые поля вводится
только английский; (2) при open/close dropdown появляется круглый/скруглённый
пузырь, которого нет в v0.1.9; (3) Opal всё ещё не похож на нижнее меню из
референса. Сверка с v0.1.9: там live-glass подключался только на поздней фазе
(`smoothstep((phase - 0.82) / 0.18)`), поэтому у маленького попапа не было
стеклянного блика; в текущей ветке callback рисовался с первого кадра.

### T8. Dropdown: убрать стеклянный пузырь (Lead)
- `GlassTransition::new` считает два прогресса: `mix` для заливки/обводки/тени
  (с первого кадра, без белой вспышки) и `backdrop_mix` для live-glass и rim.
  Backdrop появляется только после 60% раскрытия и гаснет до того, как попап
  схлопнется в триггер.
- `tests/glass.rs`: обновлены ожидания переходов; новый
  `tests/popup_glass.rs` проверяет, что сила backdrop нарастает и спадает вместе
  с поверхностью и не остаётся после закрытия.
- Визуальная проверка в Showcase (Motion gallery → Category): покадровая запись
  open/close не показывает стеклянного круга; заливка и контур плавно
  растворяются.

### T9. Opal: frosted glass как нижнее меню из референса (worker-glass)
- `Optics::new(GlassMode::Opal)` = `(sigma 17.0, lens 1.4, bevel 12.0,
  polish 0.62, saturation 1.01, adaptive 1.0)`; тяжёлое размытие, почти без
  линзы/фаски.
- Шейдер: хрома фона ×0.52, сильный подъём к перламутру на светлом, к navy на
  тёмном; на цветном сохраняется приглушённый оттенок фона.
- Материал: live-заливка Opal — лишь лёгкая глазурь (0.06 → 0.78 по tint,
  по умолчанию ~0.135), чтобы тёмный фон оставался тёмным даже в светлой теме;
  fallback остаётся непрозрачным (pearl light / navy dark).
- Glass studio: новый sample `Bottom bar` (300×64, r32, 5 иконок+подписей,
  активная капсула) — выбран по умолчанию. Фон: тёмный медиа-блок сверху,
  светлые строки снизу; цвета иконок/подписей адаптируются к половине бара.
- Проверено вживую: тёмная часть бара ≈ `(81,72,84)`, светлая ≈ `(239,241,245)`
  — совпадает с референсом (`52s` ≈ `(77,68,77)`, `55s` ≈ `(243,244,247)`).

### T10. Android: IME-мост для не-латинского ввода (worker-android)
- Причина: winit 0.30 NativeActivity не создаёт `InputConnection` и не отдаёт
  `InputEvent::TextEvent`; IME-композиция (русский, вьетнамский, CJK и т.д.)
  теряется, работают только английские key events.
- `ShowcaseActivity` + `ShowcaseImeView` + `ShowcaseInputConnection` (Java):
  прозрачный focusable editor-view, `InputConnection` пересылает preedit,
  commit, delete, editor action и soft-key события в статические native-методы;
  soft-key события перехватываются в `dispatchKeyEvent`, аппаратная клавиатура
  идёт обычным путём.
- `examples/showcase/android_ime.rs`: JNI-регистрация из `android_main`
  (`app.vm_as_ptr`), очередь событий, `request_repaint`; `raw_input_hook`
  переводит их в `Event::Ime(Preedit/Commit/DeleteSurrounding)` и key events.
- `package.py` компилирует Java (`javac`), dex (`d8`) и упаковывает
  `classes.dex`; автоопределение SDK/NDK/platform/build-tools/JDK с env
  override; манифест с `hasCode=true` и `.ShowcaseActivity`.
- Проверено на эмуляторе (Medium_Phone_API_37.0, Gboard): поле Name принимает
  `привет` в русской раскладке; клавиатура открывается/закрывается по фокусу.

### T11. Проверки и поставка (Lead + Verifier)
- `cargo fmt --check`, `cargo clippy --locked --all-targets --all-features -- -D
  warnings`, `cargo test --locked --features demo`; отдельно
  `cargo test --test glass --test showcase --test popup_glass`.
- Пересобрать release Showcase, обновить установленное приложение и запустить
  с `--opal`; пересобрать Android APK; при необходимости обновить Showcase
  website и Android CI artifact.

**Итог итерации 2 (2026-12-29):**
- Verifier не нашёл блокеров. Исправлены should-fix: inset-тостер теперь
  передаёт `backdrop_mix` в `show_frame` (новый тест
  `inset_tray_glass_backdrop_fades_with_its_chrome`), ранний toast-снимок
  масштабирует силу glass-region, обновлены `docs/EFFECTS.md`, README и
  Android README; убрано предупреждение `select_opal` на Android.
- `cargo fmt --check` — чисто; `cargo clippy --locked --all-targets
  --all-features -- -D warnings` — чисто; `cargo test --locked --features demo`
  — 66 тестовых наборов зелёные (включая Glass 11, Showcase 31, popup 1,
  toaster 15); Android check для `aarch64-linux-android` — чисто.
- Release Showcase пересобран и установлен в `/Applications/Temivu Showcase.app`
  (версия `0.1.9-local.20261229c`), запущен с `--opal`; APK пересобран:
  `target/temivu-showcase.apk` (arm64-v8a + x86_64, `classes.dex`, 57 МБ).
