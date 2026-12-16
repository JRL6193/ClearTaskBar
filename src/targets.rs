fn matches(value: &[u16], expected: &str) -> bool {
    value.iter().copied().eq(expected.encode_utf16())
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Part {
    Fill,
    Border,
}

pub fn background(kind: &[u16], name: &[u16]) -> Option<Part> {
    if !matches(kind, "Windows.UI.Xaml.Shapes.Rectangle") {
        return None;
    }
    if matches(name, "BackgroundFill") {
        Some(Part::Fill)
    } else if matches(name, "BackgroundStroke") {
        Some(Part::Border)
    } else {
        None
    }
}

pub fn frame(name: &[u16]) -> bool {
    matches(name, "TaskbarFrame")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }
    #[test]
    fn limits_changes_to_named_background_shapes() {
        let rect = wide("Windows.UI.Xaml.Shapes.Rectangle");
        assert_eq!(background(&rect, &wide("BackgroundFill")), Some(Part::Fill));
        assert_eq!(
            background(&rect, &wide("BackgroundStroke")),
            Some(Part::Border)
        );
        assert_eq!(
            background(
                &wide("Windows.UI.Xaml.Controls.Button"),
                &wide("BackgroundFill")
            ),
            None
        );
        assert_eq!(background(&rect, &wide("RunningIndicator")), None);
        assert_eq!(background(&rect, &wide("BackgroundFillOther")), None);
    }
    #[test]
    fn requires_exact_taskbar_ancestor() {
        assert!(frame(&wide("TaskbarFrame")));
        assert!(!frame(&wide("HoverFlyout")));
    }
}
