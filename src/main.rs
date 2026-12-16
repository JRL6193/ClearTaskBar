#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod desktop;
#[cfg(windows)]
mod fade;
#[cfg(windows)]
mod shared;
#[cfg(windows)]
mod xaml;

#[cfg(any(windows, test))]
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(isize)]
enum Mode {
    Default = 3,
    Clear = 1,
    Smoke = 2,
    Fade = 4,
    Classic = 5,
}

#[cfg(any(windows, test))]
impl Mode {
    fn accent(self) -> (i32, u32) {
        // ACCENT_DISABLED or ACCENT_ENABLE_TRANSPARENTGRADIENT, in AABBGGRR.
        match self {
            Self::Default | Self::Fade => (0, 0),
            Self::Clear | Self::Classic => (2, 0),
            Self::Smoke => (2, 0x80000000),
        }
    }

    fn from_id(id: isize) -> Option<Self> {
        match id {
            5 => Some(Self::Classic),
            4 => Some(Self::Fade),
            3 => Some(Self::Default),
            1 => Some(Self::Clear),
            2 => Some(Self::Smoke),
            _ => None,
        }
    }
}

#[cfg(windows)]
fn main() {
    desktop::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("ClearTaskBar requires Windows Explorer.");
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::Mode;

    #[test]
    fn clear_and_smoke_only_differ_in_alpha() {
        assert_eq!(Mode::Clear.accent(), (2, 0));
        assert_eq!(Mode::Smoke.accent(), (2, 128 << 24));
    }

    #[test]
    fn restore_disables_the_override() {
        assert_eq!(Mode::Default.accent(), (0, 0));
    }

    #[test]
    fn menu_ids_round_trip_and_ignore_unrecognized_commands() {
        for mode in [
            Mode::Default,
            Mode::Clear,
            Mode::Smoke,
            Mode::Fade,
            Mode::Classic,
        ] {
            assert_eq!(Mode::from_id(mode as isize), Some(mode));
        }
        assert_eq!(Mode::from_id(0), None);
        assert_eq!(Mode::from_id(99), None);
    }
}
