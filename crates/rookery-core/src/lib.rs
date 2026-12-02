//! # rookery-core
//!
//! Platform-agnostic, GPU-agnostic logic for the Rookery desktop host.
//!
//! Everything in this crate is deterministic and unit-testable on any CI runner:
//!
//! - [`governor`]: maps OS/user state to a per-display [`governor::FrameBudget`].
//! - [`interaction`]: the Passive ⇄ Interactive (Direct Interaction Mode) state machine.
//! - [`occlusion`]: rectangle-union coverage math used by the OS occlusion probes.
//! - [`settings`]: versioned, atomically persisted host settings.
//!
//! OS-specific code lives in `rookery-platform`; rendering lives in `rookery-render`.

pub mod geometry;
pub mod gothic;
pub mod governor;
pub mod interaction;
pub mod koi;
pub mod manifest;
pub mod nebula;
pub mod occlusion;
pub mod orbital;
pub mod settings;
pub mod shinjuku;
pub mod world;

pub use geometry::{DisplayId, Rect};
pub use gothic::{
    BuildingArchetype, BuildingPlacement, CityBlockPlot, CityBlueprint, ElevatedGothicTrain,
    ElevatedHighwaySpan, GOTHIC_PALETTE_NAMES, GaragePortal, GothicAirship, GothicMetropolisState,
    GothicMetropolisStats, GothicPalette, GothicVehicle, GothicVehicleKind, SearchlightBeam,
    SteamPlume, StreetAvenue, TrafficDensity, TrafficSignal, UndergroundPortal, VehicleRoute,
    WalkwayPedestrian, WalkwaySpan, WalkwayStyle,
};
pub use koi::{
    BambooFountain, Dragonfly, DriftPetal, FloatingLantern, FoodPellet, KOI_THEME_COUNT,
    KOI_THEME_NAMES, KoiFish, KoiPondState, KoiPondStats, KoiSoundCue, KoiVariety, LilyPad,
    PondFrog, PondRock, PondTheme, PondTurtle, SpoutPhase, WaterRipple, WaterSwirl,
};
pub use manifest::{
    AppArchetype, AppBudgets, AppControl, AppManifest, AppMetadata, AppTheme, DayNightMapping,
    ScheduleMode,
};
pub use nebula::{
    Comet, ConstellationEdge, CosmicNebulaState, CosmicNebulaStats, DustFlowRegime, DustMote,
    Meteor, NEBULA_PALETTE_COUNT, NEBULA_PALETTE_NAMES, NebulaPalette, NebulaSoundCue, NurseryStar,
    Pulsar, Shockwave, StarStage, StirWake,
};
pub use orbital::{
    ALL_CAMERA_FEEDS, AgentKind, AgentZone, CameraDrone, CameraFeedId, CameraLayout,
    CameraRigState, ElevatorDeck, ElevatorState, LandingPadId, ORBITAL_PALETTE_NAMES,
    ORBITAL_STATE_FILE_NAME, OrbitalHavenState, OrbitalHavenStats, OrbitalPalette, ShipClass,
    ShipFlightPhase, Spacecraft, StationAgent, StationEventKind, WalkerBotState,
};
pub use settings::{AudioSettings, Settings};
pub use shinjuku::{
    AlleyCat, AwningDrip, ElevatedTrain, Pedestrian, PuddleSplash, RainLayer, Raindrop,
    SHINJUKU_PALETTE_NAMES, ShinjukuInteraction, ShinjukuPalette, ShinjukuRainState, ShinjukuStats,
    SteamParticle, TrafficLightState, Vehicle, VehicleKind,
};
pub use world::{
    Bird, BirdBath, BirdHouse, BirdSpecies, BirdState, Branch, FOREST_TREE_SPACING, FaunaSpecies,
    FaunaState, FoliageBud, Lantern, Nest, Perch, PlantSign, Snack, SnackType, TreeRecord,
    TreeSpecies, TreeSummary, WORLD_STATE_FILE_NAME, WoodlandFauna, WorldRng, WorldState,
    WorldStats,
};

/// A scene's hint to the governor about how much motion it currently has.
///
/// Ambient scenes report [`Activity::Idle`] most of the time (e.g. a tree growing
/// imperceptibly) and [`Activity::Animating`] when something visually fast happens
/// (e.g. a bird flies across the screen), letting the governor ramp the frame rate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Activity {
    #[default]
    Idle,
    Animating,
}
