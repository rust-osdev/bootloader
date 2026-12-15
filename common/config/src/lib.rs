#![no_std]

use arrayvec::ArrayVec;
use serde::{Deserialize, Serialize};

/// Maximum number of preferred framebuffer resolutions.
pub const MAX_PREFERRED_RESOLUTIONS: usize = 16;

/// A fixed-capacity list of preferred framebuffer resolutions.
pub type PreferredResolutions = ArrayVec<(u64, u64), MAX_PREFERRED_RESOLUTIONS>;

/// Configures the boot behavior of the bootloader.
#[derive(Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct BootConfig {
    /// Configuration for the frame buffer setup.
    pub frame_buffer: FrameBuffer,

    /// The minimum log level that is printed to the screen during boot.
    ///
    /// The default is [`LevelFilter::Trace`].
    pub log_level: LevelFilter,

    /// Whether the bootloader should print log messages to the framebuffer during boot.
    ///
    /// Enabled by default.
    pub frame_buffer_logging: bool,

    /// Whether the bootloader should print log messages to the serial port during boot.
    ///
    /// Enabled by default.
    pub serial_logging: bool,

    #[doc(hidden)]
    pub _test_sentinel: u64,
}

impl Default for BootConfig {
    fn default() -> Self {
        Self {
            frame_buffer: Default::default(),
            log_level: Default::default(),
            frame_buffer_logging: true,
            serial_logging: true,
            _test_sentinel: 0,
        }
    }
}

/// Configuration for the frame buffer used for graphical output.
#[derive(Serialize, Deserialize, Debug, Default, PartialEq, Eq, Clone)]
#[serde(default)]
#[non_exhaustive]
pub struct FrameBuffer {
    /// Minimum framebuffer height required.
    ///
    /// Modes below this height will not be selected.
    pub minimum_framebuffer_height: Option<u64>,

    /// Minimum framebuffer width required.
    ///
    /// Modes below this width will not be selected.
    pub minimum_framebuffer_width: Option<u64>,

    /// Maximum framebuffer height allowed.
    ///
    /// Modes above this height will not be selected.
    pub maximum_framebuffer_height: Option<u64>,

    /// Maximum framebuffer width allowed.
    ///
    /// Modes above this width will not be selected.
    pub maximum_framebuffer_width: Option<u64>,

    /// Preferred framebuffer resolutions, ordered from most to least preferred.
    ///
    /// The bootloader selects the first supported resolution satisfying
    /// the configured minimum and maximum dimensions. If none match, it
    /// selects the largest supported resolution satisfying those constraints.
    /// At most [`MAX_PREFERRED_RESOLUTIONS`] entries are supported.
    pub preferred_framebuffer_resolutions: PreferredResolutions,
}

/// An enum representing the available verbosity level filters of the logger.
///
/// Based on
/// <https://github.com/rust-lang/log/blob/dc32ab999f52805d5ce579b526bd9d9684c38d1a/src/lib.rs#L552-565>
#[derive(
    Serialize, Deserialize, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default,
)]
pub enum LevelFilter {
    /// A level lower than all log levels.
    Off,
    /// Corresponds to the `Error` log level.
    Error,
    /// Corresponds to the `Warn` log level.
    Warn,
    /// Corresponds to the `Info` log level.
    Info,
    /// Corresponds to the `Debug` log level.
    Debug,
    /// Corresponds to the `Trace` log level.
    #[default]
    Trace,
}
