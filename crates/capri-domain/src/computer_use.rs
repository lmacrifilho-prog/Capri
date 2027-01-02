//! Contratos puros e limites para Computer Use em modo OBSERVE.
//!
//! Este módulo não conhece HWND, COM, Win32, GPUI ou providers. Identificadores
//! de alvo são opacos e efêmeros; snapshots são dados não confiáveis e não
//! devem ser persistidos por padrão.

use std::collections::BTreeSet;
use std::fmt;
use zeroize::Zeroize;

/// Best-effort zeroization for optional user-visible strings collected from UIA.
fn zeroize_optional_string(value: &mut Option<String>) {
    if let Some(value) = value.as_mut() {
        value.zeroize();
    }
}

pub const HARD_MAX_WINDOWS: usize = 128;
pub const HARD_MAX_ELEMENTS: usize = 4096;
pub const HARD_MAX_TREE_DEPTH: u8 = 64;
pub const HARD_MAX_FRAME_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_LABEL_BYTES: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComputerUseFailure {
    InvalidIdentifier,
    InvalidBounds,
    InvalidMetadata,
    InvalidFrame,
    InvalidLimits,
}

impl fmt::Display for ComputerUseFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidIdentifier => "identificador opaco inválido",
            Self::InvalidBounds => "limites geométricos inválidos",
            Self::InvalidMetadata => "metadados de observação inválidos",
            Self::InvalidFrame => "quadro de captura inválido",
            Self::InvalidLimits => "limites de observação inválidos",
        })
    }
}

impl std::error::Error for ComputerUseFailure {}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WindowTargetId(String);

impl WindowTargetId {
    /// IDs devem ser gerados pelo adapter e não podem conter HWND, caminho ou título.
    pub fn new(value: impl Into<String>) -> Result<Self, ComputerUseFailure> {
        let value = value.into();
        if !(16..=96).contains(&value.len())
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            return Err(ComputerUseFailure::InvalidIdentifier);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ElementId(String);

impl ElementId {
    pub fn new(value: impl Into<String>) -> Result<Self, ComputerUseFailure> {
        let value = value.into();
        if !(16..=96).contains(&value.len())
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            return Err(ComputerUseFailure::InvalidIdentifier);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservedBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl ObservedBounds {
    pub fn new(x: i32, y: i32, width: u32, height: u32) -> Result<Self, ComputerUseFailure> {
        if width == 0 || height == 0 || width > 32_768 || height > 32_768 {
            return Err(ComputerUseFailure::InvalidBounds);
        }
        Ok(Self {
            x,
            y,
            width,
            height,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowSnapshot {
    target_id: WindowTargetId,
    process_id: u32,
    process_started_at_ms: Option<u64>,
    application_label: String,
    title: Option<String>,
    bounds: Option<ObservedBounds>,
    is_visible: bool,
    is_minimized: bool,
}

impl WindowSnapshot {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        target_id: WindowTargetId,
        process_id: u32,
        process_started_at_ms: Option<u64>,
        application_label: impl Into<String>,
        title: Option<String>,
        bounds: Option<ObservedBounds>,
        is_visible: bool,
        is_minimized: bool,
    ) -> Result<Self, ComputerUseFailure> {
        let application_label = application_label.into();
        if process_id == 0
            || application_label.trim().is_empty()
            || application_label.len() > MAX_LABEL_BYTES
            || application_label.chars().any(char::is_control)
            || title.as_ref().is_some_and(|value| {
                value.len() > MAX_LABEL_BYTES || value.chars().any(char::is_control)
            })
            || process_started_at_ms == Some(0)
        {
            return Err(ComputerUseFailure::InvalidMetadata);
        }
        Ok(Self {
            target_id,
            process_id,
            process_started_at_ms,
            application_label,
            title,
            bounds,
            is_visible,
            is_minimized,
        })
    }

    pub fn target_id(&self) -> &WindowTargetId {
        &self.target_id
    }
    pub const fn process_id(&self) -> u32 {
        self.process_id
    }
    pub const fn process_started_at_ms(&self) -> Option<u64> {
        self.process_started_at_ms
    }
    pub fn application_label(&self) -> &str {
        &self.application_label
    }
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }
    pub const fn bounds(&self) -> Option<ObservedBounds> {
        self.bounds
    }
    pub const fn is_visible(&self) -> bool {
        self.is_visible
    }
    pub const fn is_minimized(&self) -> bool {
        self.is_minimized
    }
}

impl Drop for WindowSnapshot {
    fn drop(&mut self) {
        self.application_label.zeroize();
        zeroize_optional_string(&mut self.title);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationElementSnapshot {
    element_id: ElementId,
    parent_id: Option<ElementId>,
    depth: u8,
    control_type: String,
    automation_id: Option<String>,
    accessible_name: Option<String>,
    bounds: Option<ObservedBounds>,
    is_password: bool,
    is_offscreen: bool,
}

impl AutomationElementSnapshot {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        element_id: ElementId,
        parent_id: Option<ElementId>,
        depth: u8,
        control_type: impl Into<String>,
        automation_id: Option<String>,
        accessible_name: Option<String>,
        bounds: Option<ObservedBounds>,
        is_password: bool,
        is_offscreen: bool,
    ) -> Result<Self, ComputerUseFailure> {
        let control_type = control_type.into();
        if control_type.trim().is_empty()
            || control_type.len() > 96
            || control_type.chars().any(char::is_control)
            || automation_id.as_ref().is_some_and(|value| {
                value.len() > MAX_LABEL_BYTES || value.chars().any(char::is_control)
            })
            || accessible_name.as_ref().is_some_and(|value| {
                value.len() > MAX_LABEL_BYTES || value.chars().any(char::is_control)
            })
            || (is_password && (automation_id.is_some() || accessible_name.is_some()))
        {
            return Err(ComputerUseFailure::InvalidMetadata);
        }
        Ok(Self {
            element_id,
            parent_id,
            depth,
            control_type,
            automation_id,
            accessible_name,
            bounds,
            is_password,
            is_offscreen,
        })
    }

    pub fn element_id(&self) -> &ElementId {
        &self.element_id
    }
    pub fn parent_id(&self) -> Option<&ElementId> {
        self.parent_id.as_ref()
    }
    pub const fn depth(&self) -> u8 {
        self.depth
    }
    pub fn control_type(&self) -> &str {
        &self.control_type
    }
    pub fn automation_id(&self) -> Option<&str> {
        self.automation_id.as_deref()
    }
    pub fn accessible_name(&self) -> Option<&str> {
        self.accessible_name.as_deref()
    }
    pub const fn bounds(&self) -> Option<ObservedBounds> {
        self.bounds
    }
    pub const fn is_password(&self) -> bool {
        self.is_password
    }
    pub const fn is_offscreen(&self) -> bool {
        self.is_offscreen
    }
}

impl Drop for AutomationElementSnapshot {
    fn drop(&mut self) {
        self.control_type.zeroize();
        zeroize_optional_string(&mut self.automation_id);
        zeroize_optional_string(&mut self.accessible_name);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowInspection {
    window: WindowSnapshot,
    elements: Vec<AutomationElementSnapshot>,
}

impl WindowInspection {
    pub fn new(window: WindowSnapshot, elements: Vec<AutomationElementSnapshot>) -> Self {
        Self { window, elements }
    }

    pub fn window(&self) -> &WindowSnapshot {
        &self.window
    }
    pub fn elements(&self) -> &[AutomationElementSnapshot] {
        &self.elements
    }

    /// Validação estrutural do snapshot serializado; não prova que o alvo ainda existe.
    pub fn validate_tree(
        &self,
        max_elements: usize,
        max_depth: u8,
    ) -> Result<(), ComputerUseFailure> {
        if self.elements.len() > max_elements {
            return Err(ComputerUseFailure::InvalidLimits);
        }
        let mut ids = BTreeSet::new();
        let mut roots = 0usize;
        for element in &self.elements {
            if element.depth() > max_depth || !ids.insert(element.element_id().clone()) {
                return Err(ComputerUseFailure::InvalidMetadata);
            }
            if element.parent_id().is_none() {
                roots += 1;
                if element.depth() != 0 {
                    return Err(ComputerUseFailure::InvalidMetadata);
                }
            }
        }
        if !self.elements.is_empty() && roots != 1 {
            return Err(ComputerUseFailure::InvalidMetadata);
        }
        for element in &self.elements {
            if let Some(parent_id) = element.parent_id() {
                let Some(parent) = self
                    .elements
                    .iter()
                    .find(|candidate| candidate.element_id() == parent_id)
                else {
                    return Err(ComputerUseFailure::InvalidMetadata);
                };
                if element.depth() != parent.depth().saturating_add(1) {
                    return Err(ComputerUseFailure::InvalidMetadata);
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    Bgra8,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CapturedFrame {
    width: u32,
    height: u32,
    stride_bytes: u32,
    pixel_format: PixelFormat,
    captured_at_ms: u64,
    pixels: Vec<u8>,
}

impl Drop for CapturedFrame {
    fn drop(&mut self) {
        self.pixels.zeroize();
    }
}

impl CapturedFrame {
    pub fn new(
        width: u32,
        height: u32,
        stride_bytes: u32,
        captured_at_ms: u64,
        pixels: Vec<u8>,
    ) -> Result<Self, ComputerUseFailure> {
        let row_bytes = width
            .checked_mul(4)
            .ok_or(ComputerUseFailure::InvalidFrame)?;
        let expected_bytes = (stride_bytes as usize)
            .checked_mul(height as usize)
            .ok_or(ComputerUseFailure::InvalidFrame)?;
        if width == 0
            || height == 0
            || width > 16_384
            || height > 16_384
            || stride_bytes < row_bytes
            || captured_at_ms == 0
            || pixels.len() != expected_bytes
            || pixels.len() > HARD_MAX_FRAME_BYTES
        {
            let mut pixels = pixels;
            pixels.zeroize();
            return Err(ComputerUseFailure::InvalidFrame);
        }
        Ok(Self {
            width,
            height,
            stride_bytes,
            pixel_format: PixelFormat::Bgra8,
            captured_at_ms,
            pixels,
        })
    }

    pub const fn width(&self) -> u32 {
        self.width
    }
    pub const fn height(&self) -> u32 {
        self.height
    }
    pub const fn stride_bytes(&self) -> u32 {
        self.stride_bytes
    }
    pub const fn pixel_format(&self) -> PixelFormat {
        self.pixel_format
    }
    pub const fn captured_at_ms(&self) -> u64 {
        self.captured_at_ms
    }
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
    pub fn byte_len(&self) -> usize {
        self.pixels.len()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservationLimits {
    max_windows: usize,
    max_elements: usize,
    max_depth: u8,
    max_frame_bytes: usize,
}

impl ObservationLimits {
    pub fn new(
        max_windows: usize,
        max_elements: usize,
        max_depth: u8,
        max_frame_bytes: usize,
    ) -> Result<Self, ComputerUseFailure> {
        if max_windows == 0
            || max_windows > HARD_MAX_WINDOWS
            || max_elements == 0
            || max_elements > HARD_MAX_ELEMENTS
            || max_depth == 0
            || max_depth > HARD_MAX_TREE_DEPTH
            || max_frame_bytes == 0
            || max_frame_bytes > HARD_MAX_FRAME_BYTES
        {
            return Err(ComputerUseFailure::InvalidLimits);
        }
        Ok(Self {
            max_windows,
            max_elements,
            max_depth,
            max_frame_bytes,
        })
    }

    pub const fn max_windows(self) -> usize {
        self.max_windows
    }
    pub const fn max_elements(self) -> usize {
        self.max_elements
    }
    pub const fn max_depth(self) -> u8 {
        self.max_depth
    }
    pub const fn max_frame_bytes(self) -> usize {
        self.max_frame_bytes
    }
}

impl Default for ObservationLimits {
    fn default() -> Self {
        Self {
            max_windows: 64,
            max_elements: 2048,
            max_depth: 32,
            max_frame_bytes: 16 * 1024 * 1024,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window() -> WindowSnapshot {
        WindowSnapshot::new(
            WindowTargetId::new("window-0123456789").unwrap(),
            42,
            Some(1_700_000_000_000),
            "test-app",
            Some("safe title".to_owned()),
            Some(ObservedBounds::new(0, 0, 800, 600).unwrap()),
            true,
            false,
        )
        .unwrap()
    }

    #[test]
    fn target_identifiers_are_opaque_and_reject_handles_or_paths() {
        assert!(WindowTargetId::new("window-0123456789").is_ok());
        assert!(WindowTargetId::new("123").is_err());
        assert!(WindowTargetId::new("window:C:\\secret").is_err());
    }

    #[test]
    fn password_elements_cannot_expose_identifiers_or_accessible_names() {
        let with_automation_id = AutomationElementSnapshot::new(
            ElementId::new("element-password-id").unwrap(),
            None,
            0,
            "Edit",
            Some("sensitive-control-id".to_owned()),
            None,
            None,
            true,
            false,
        );
        assert!(with_automation_id.is_err());

        let with_accessible_name = AutomationElementSnapshot::new(
            ElementId::new("element-password-name").unwrap(),
            None,
            0,
            "Edit",
            None,
            Some("secret text".to_owned()),
            None,
            true,
            false,
        );
        assert!(with_accessible_name.is_err());
    }

    #[test]
    fn tree_requires_unique_ids_one_root_and_valid_parent_depth() {
        let root = ElementId::new("element-root-0001").unwrap();
        let child = ElementId::new("element-child-001").unwrap();
        let inspection = WindowInspection::new(
            window(),
            vec![
                AutomationElementSnapshot::new(
                    root.clone(),
                    None,
                    0,
                    "Window",
                    None,
                    None,
                    None,
                    false,
                    false,
                )
                .unwrap(),
                AutomationElementSnapshot::new(
                    child,
                    Some(root),
                    1,
                    "Button",
                    None,
                    Some("OK".to_owned()),
                    None,
                    false,
                    false,
                )
                .unwrap(),
            ],
        );
        assert!(inspection.validate_tree(10, 8).is_ok());
    }

    #[test]
    fn tree_rejects_missing_parent_and_duplicate_ids() {
        let root = ElementId::new("element-root-0001").unwrap();
        let missing = ElementId::new("element-missing-01").unwrap();
        let invalid = WindowInspection::new(
            window(),
            vec![
                AutomationElementSnapshot::new(
                    root.clone(),
                    Some(missing),
                    1,
                    "Button",
                    None,
                    None,
                    None,
                    false,
                    false,
                )
                .unwrap(),
            ],
        );
        assert!(invalid.validate_tree(10, 8).is_err());

        let duplicate = WindowInspection::new(
            window(),
            vec![
                AutomationElementSnapshot::new(
                    root.clone(),
                    None,
                    0,
                    "Window",
                    None,
                    None,
                    None,
                    false,
                    false,
                )
                .unwrap(),
                AutomationElementSnapshot::new(
                    root, None, 0, "Window", None, None, None, false, false,
                )
                .unwrap(),
            ],
        );
        assert!(duplicate.validate_tree(10, 8).is_err());
    }

    #[test]
    fn optional_accessibility_text_buffers_can_be_zeroized() {
        let mut label = Some("sensitive accessible name".to_owned());
        zeroize_optional_string(&mut label);
        assert_eq!(label.as_deref(), Some(""));

        let mut absent = None;
        zeroize_optional_string(&mut absent);
        assert_eq!(absent, None);
    }

    #[test]
    fn frame_requires_exact_bounded_bgra_layout() {
        let frame = CapturedFrame::new(2, 2, 8, 1, vec![0; 16]).unwrap();
        assert_eq!(frame.byte_len(), 16);
        assert!(CapturedFrame::new(2, 2, 8, 1, vec![0; 15]).is_err());
        assert!(CapturedFrame::new(2, 2, 4, 1, vec![0; 8]).is_err());
    }

    #[test]
    fn observation_limits_cannot_disable_hard_bounds() {
        assert!(ObservationLimits::new(0, 10, 1, 10).is_err());
        assert!(ObservationLimits::new(HARD_MAX_WINDOWS + 1, 10, 1, 10).is_err());
        assert!(ObservationLimits::new(1, 1, 1, HARD_MAX_FRAME_BYTES + 1).is_err());
    }
}
