//! Adaptador privado de UI Automation para inspeção OBSERVE somente leitura.
//!
//! Objetos COM/UIA nascem, são usados e descartados dentro do worker MTA existente.
//! Somente snapshots limitados e sanitizados atravessam a fronteira de Application.
//! Nomes acessíveis e AutomationIds não são coletados nesta primeira fatia.

#![cfg(windows)]
#![forbid(unsafe_code)]

use capri_application::computer_use::{DesktopAdapterFailure, ObservationContext};
use capri_domain::computer_use::{
    AutomationElementSnapshot, ElementId, ObservationLimits, ObservedBounds, WindowInspection,
    WindowSnapshot,
};
use uiautomation::types::Handle as UiaHandle;
use uiautomation::{UIAutomation, UIElement, UITreeWalker};
use windows::Win32::Foundation::HWND as WindowsHwnd;
use windows::Win32::UI::Accessibility::IUIAutomationElement;
use windows::core::Interface;
use winsafe::HWND;
use winsafe::prelude::Handle as WinSafeHandle;

const UIA_E_ELEMENTNOTAVAILABLE: i32 = 0x8004_0201u32 as i32;
const UIA_E_TIMEOUT: i32 = 0x8013_1505u32 as i32;
const UIA_E_NOTSUPPORTED: i32 = 0x8004_0204u32 as i32;
const E_ACCESSDENIED: i32 = 0x8007_0005u32 as i32;

pub(super) fn inspect_window(
    hwnd: HWND,
    window: WindowSnapshot,
    limits: ObservationLimits,
    context: &ObservationContext,
) -> Result<WindowInspection, DesktopAdapterFailure> {
    context.check()?;
    let automation = UIAutomation::new_direct().map_err(map_uia_error)?;
    let walker = automation
        .get_control_view_walker()
        .map_err(map_uia_error)?;
    let native_hwnd = WindowsHwnd(WinSafeHandle::ptr(&hwnd));
    let root = automation
        .element_from_handle(UiaHandle::from(native_hwnd))
        .map_err(map_uia_error)?;
    if is_null_element(&root) {
        return Err(DesktopAdapterFailure::TargetChanged);
    }

    let mut elements = Vec::with_capacity(limits.max_elements().min(256));
    let mut next_id = 0usize;
    collect_element(
        &root,
        &walker,
        None,
        0,
        limits,
        context,
        &mut next_id,
        &mut elements,
    )?;
    context.check()?;
    Ok(WindowInspection::new(window, elements))
}

fn collect_element(
    element: &UIElement,
    walker: &UITreeWalker,
    parent_id: Option<ElementId>,
    depth: u8,
    limits: ObservationLimits,
    context: &ObservationContext,
    next_id: &mut usize,
    output: &mut Vec<AutomationElementSnapshot>,
) -> Result<(), DesktopAdapterFailure> {
    context.check()?;
    if is_null_element(element) {
        return Err(DesktopAdapterFailure::TargetChanged);
    }
    if output.len() >= limits.max_elements() {
        return Err(DesktopAdapterFailure::LimitExceeded);
    }

    let element_id = ElementId::new(format!("element-{next_id:016x}"))
        .map_err(|_| DesktopAdapterFailure::Internal)?;
    *next_id = next_id
        .checked_add(1)
        .ok_or(DesktopAdapterFailure::LimitExceeded)?;

    // IsPassword é consultado antes de qualquer outra propriedade do elemento.
    let is_password = element.is_password().map_err(map_uia_error)?;
    context.check()?;
    let control_type = format!("{:?}", element.get_control_type().map_err(map_uia_error)?);
    context.check()?;
    let is_offscreen = element.is_offscreen().map_err(map_uia_error)?;
    context.check()?;
    let bounds = read_optional_bounds(element, context)?;

    let snapshot = AutomationElementSnapshot::new(
        element_id.clone(),
        parent_id,
        depth,
        control_type,
        None,
        None,
        bounds,
        is_password,
        is_offscreen,
    )
    .map_err(|_| DesktopAdapterFailure::Internal)?;
    output.push(snapshot);

    // O walker fornece um filho por chamada e não materializa descendentes sem limite.
    let first = first_child(walker, element, context)?;
    if depth >= limits.max_depth() {
        return if first.is_some() {
            Err(DesktopAdapterFailure::LimitExceeded)
        } else {
            Ok(())
        };
    }

    let mut child = first;
    while let Some(current) = child {
        collect_element(
            &current,
            walker,
            Some(element_id.clone()),
            depth.saturating_add(1),
            limits,
            context,
            next_id,
            output,
        )?;
        child = next_sibling(walker, &current, context)?;
    }
    Ok(())
}

fn first_child(
    walker: &UITreeWalker,
    parent: &UIElement,
    context: &ObservationContext,
) -> Result<Option<UIElement>, DesktopAdapterFailure> {
    context.check()?;
    let child = walker.get_first_child(parent).map_err(map_uia_error)?;
    context.check()?;
    Ok((!is_null_element(&child)).then_some(child))
}

fn next_sibling(
    walker: &UITreeWalker,
    element: &UIElement,
    context: &ObservationContext,
) -> Result<Option<UIElement>, DesktopAdapterFailure> {
    context.check()?;
    let sibling = walker.get_next_sibling(element).map_err(map_uia_error)?;
    context.check()?;
    Ok((!is_null_element(&sibling)).then_some(sibling))
}

fn read_optional_bounds(
    element: &UIElement,
    context: &ObservationContext,
) -> Result<Option<ObservedBounds>, DesktopAdapterFailure> {
    context.check()?;
    let rectangle = match element.get_bounding_rectangle() {
        Ok(rectangle) => rectangle,
        Err(error) => match map_uia_error(error) {
            DesktopAdapterFailure::Unsupported => return Ok(None),
            failure => return Err(failure),
        },
    };
    context.check()?;
    let left = rectangle.get_left();
    let top = rectangle.get_top();
    let width = rectangle
        .get_right()
        .checked_sub(left)
        .and_then(|v| u32::try_from(v).ok());
    let height = rectangle
        .get_bottom()
        .checked_sub(top)
        .and_then(|v| u32::try_from(v).ok());
    match (width, height) {
        (Some(width), Some(height)) if width > 0 && height > 0 => {
            ObservedBounds::new(left, top, width, height)
                .map(Some)
                .map_err(|_| DesktopAdapterFailure::Internal)
        }
        _ => Ok(None),
    }
}

fn is_null_element(element: &UIElement) -> bool {
    let interface: &IUIAutomationElement = element.as_ref();
    interface.as_raw().is_null()
}

fn map_uia_error(error: uiautomation::Error) -> DesktopAdapterFailure {
    match error.code() {
        code if code == UIA_E_ELEMENTNOTAVAILABLE => DesktopAdapterFailure::TargetChanged,
        code if code == UIA_E_NOTSUPPORTED => DesktopAdapterFailure::Unsupported,
        code if code == UIA_E_TIMEOUT => DesktopAdapterFailure::TimedOut,
        code if code == E_ACCESSDENIED => DesktopAdapterFailure::AccessDenied,
        code if code == uiautomation::errors::ERR_NOTFOUND => DesktopAdapterFailure::TargetChanged,
        code if code == uiautomation::errors::ERR_TIMEOUT => DesktopAdapterFailure::TimedOut,
        _ => DesktopAdapterFailure::Internal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uia_error_codes_are_reported_as_explicit_failures() {
        assert_eq!(
            map_uia_error(uiautomation::Error::new(UIA_E_ELEMENTNOTAVAILABLE, "stale")),
            DesktopAdapterFailure::TargetChanged
        );
        assert_eq!(
            map_uia_error(uiautomation::Error::new(UIA_E_NOTSUPPORTED, "unsupported")),
            DesktopAdapterFailure::Unsupported
        );
        assert_eq!(
            map_uia_error(uiautomation::Error::new(UIA_E_TIMEOUT, "timeout")),
            DesktopAdapterFailure::TimedOut
        );
        assert_eq!(
            map_uia_error(uiautomation::Error::new(E_ACCESSDENIED, "denied")),
            DesktopAdapterFailure::AccessDenied
        );
    }
    #[test]
    fn uia_element_ids_are_opaque_and_satisfy_domain_constraints() {
        let first = ElementId::new("element-0000000000000000").unwrap();
        let second = ElementId::new("element-0000000000000001").unwrap();
        assert_ne!(first, second);
    }
}
