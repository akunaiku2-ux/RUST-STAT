//! Typed consumption rules; framework adapters must realize these contracts in their controls.

use std::error::Error;
use std::fmt::{Display, Formatter};

use crate::{IconId, IconSize};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NavigationItem {
    icon: IconId,
    label: &'static str,
    accessible_name: &'static str,
}

impl NavigationItem {
    pub fn new(
        icon: IconId,
        label: &'static str,
        accessible_name: &'static str,
    ) -> Result<Self, UsageError> {
        if label.trim().is_empty() {
            return Err(UsageError::EmptyLabel);
        }
        if accessible_name.trim().is_empty() {
            return Err(UsageError::MissingAccessibleName);
        }
        Ok(Self {
            icon,
            label,
            accessible_name,
        })
    }

    pub const fn icon(self) -> IconId {
        self.icon
    }

    pub const fn label(self) -> &'static str {
        self.label
    }

    pub const fn accessible_name(self) -> &'static str {
        self.accessible_name
    }

    pub const fn icon_size(self) -> IconSize {
        IconSize::Navigation
    }
}

/// The five workspace destinations; every item deliberately pairs an icon with a visible label.
pub fn main_navigation() -> [NavigationItem; 5] {
    [
        NavigationItem {
            icon: IconId::Table,
            label: "Data Studio",
            accessible_name: "Data Studio",
        },
        NavigationItem {
            icon: IconId::Calculator,
            label: "Analyze & Console",
            accessible_name: "Analyze and Console",
        },
        NavigationItem {
            icon: IconId::Cube,
            label: "Model Canvas",
            accessible_name: "Model Canvas",
        },
        NavigationItem {
            icon: IconId::DocumentData,
            label: "Output Studio",
            accessible_name: "Output Studio",
        },
        NavigationItem {
            icon: IconId::Settings,
            label: "Settings",
            accessible_name: "Settings",
        },
    ]
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IconOnlyControl {
    icon: IconId,
    tooltip: &'static str,
    accessible_name: &'static str,
}

impl IconOnlyControl {
    pub fn new(
        icon: IconId,
        tooltip: &'static str,
        accessible_name: &'static str,
    ) -> Result<Self, UsageError> {
        if tooltip.trim().is_empty() {
            return Err(UsageError::MissingTooltip);
        }
        if accessible_name.trim().is_empty() {
            return Err(UsageError::MissingAccessibleName);
        }
        Ok(Self {
            icon,
            tooltip,
            accessible_name,
        })
    }

    pub const fn icon(self) -> IconId {
        self.icon
    }

    pub const fn tooltip(self) -> &'static str {
        self.tooltip
    }

    pub const fn accessible_name(self) -> &'static str {
        self.accessible_name
    }

    pub const fn icon_size(self) -> IconSize {
        IconSize::Button
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DenseRowIcon {
    icon: IconId,
    row_label: &'static str,
}

impl DenseRowIcon {
    pub fn new(icon: IconId, row_label: &'static str) -> Result<Self, UsageError> {
        if row_label.trim().is_empty() {
            return Err(UsageError::EmptyLabel);
        }
        Ok(Self { icon, row_label })
    }

    pub const fn icon(self) -> IconId {
        self.icon
    }

    pub const fn row_label(self) -> &'static str {
        self.row_label
    }

    pub const fn icon_size(self) -> IconSize {
        IconSize::Dense
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UsageError {
    EmptyLabel,
    MissingTooltip,
    MissingAccessibleName,
}

impl Display for UsageError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyLabel => formatter.write_str("a visible label is required"),
            Self::MissingTooltip => formatter.write_str("an icon-only control requires a tooltip"),
            Self::MissingAccessibleName => formatter.write_str("an accessible name is required"),
        }
    }
}

impl Error for UsageError {}

#[cfg(test)]
mod tests {
    use super::{DenseRowIcon, IconOnlyControl, NavigationItem, main_navigation};
    use crate::{IconId, IconSize};

    #[test]
    fn navigation_always_has_an_icon_and_label() {
        for item in main_navigation() {
            assert!(!item.label().is_empty());
            assert!(!item.accessible_name().is_empty());
            assert_eq!(item.icon_size(), IconSize::Navigation);
        }
        assert!(NavigationItem::new(IconId::Add, "", "Add").is_err());
    }

    #[test]
    fn icon_only_controls_require_tooltip_and_accessible_name() {
        assert!(IconOnlyControl::new(IconId::Add, "", "Add").is_err());
        assert!(IconOnlyControl::new(IconId::Add, "Add", " ").is_err());
        let control = IconOnlyControl::new(IconId::Add, "Add document", "Add document").unwrap();
        assert_eq!(control.icon_size(), IconSize::Button);
        assert_eq!(control.tooltip(), "Add document");
    }

    #[test]
    fn dense_rows_use_sixteen_px_and_keep_their_label() {
        let icon = DenseRowIcon::new(IconId::DocumentData, "Quarterly data").unwrap();
        assert_eq!(icon.icon_size(), IconSize::Dense);
        assert_eq!(icon.icon_size().pixels(), 16);
        assert_eq!(icon.row_label(), "Quarterly data");
    }
}
