//! Paint, interaction, and motion APIs for custom egui widgets.
#![doc = include_str!("../docs/EFFECTS.md")]

pub use crate::buoyant::Buoyant;
pub use crate::fade_out::{FadeOut, FadeOutState};
pub use crate::glass::{
    Glass, GlassBackdrop, GlassMode, GlassProfile, GlassRegion, GlassRenderer, GlassTuning,
};
pub use crate::lighting::{
    LightEffects, LightQuality, LightSpill, LightSurface, LightTracking, Vesper,
};
pub use crate::liquid::{
    Droplet, DropletAnchor, DropletGroup, DropletPart, DropletResize, LiquidStyle,
    SurfaceTransition, droplet_part_rect,
};
pub use crate::motion::{
    Decay, ElasticDrag, MotionRole, MotionSample, MotionSpec, MotionTrack, MotionValue, Spring,
    SpringOverscroll, SpringPreset, Tween, animate_bool, animate_f32, cycle, press, press_corners,
    press_scale, press_shape, reset, rubber_band, scale_around, spring_bool, spring_f32,
    spring_f32_with_damping, spring_f32_with_settings, spring_size, tracking_alpha,
};
pub use crate::motion_controls::{label_reel, paint_tapered_capsule, press_amount};
pub use crate::progress::{
    CircularLoading, CircularProgress, CircularSize, Motion, Progress, SpinnerStyle,
};
pub use crate::relay::{
    Relay, RelayDrive, RelayEndpoint, RelayFade, RelayFit, RelayPose, RelaySide, RelaySnapshot,
    RelayStyle,
};
pub use crate::veil::Veil;
pub use crate::{
    Easing, EffectSurface, FloatingMotion, MotionSettings, PageTransition, SlideSelect,
    SlideSelection,
};
