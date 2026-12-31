#![cfg(feature = "gui")]
use i_slint_core::{
    accessibility::AccessibleStringProperty, item_tree::ItemRc, items::AccessibleRole,
    window::WindowInner,
};
use slint::ComponentHandle;
use std::time::Duration;
slint::slint! { import { MobileWindow } from "ui/mobile.slint"; export { MobileWindow } }

fn button(ui: &MobileWindow, label: &str) -> ItemRc {
    ItemRc::new_root(WindowInner::from_pub(ui.window()).component())
        .visit_descendants(|item| {
            if item.accessible_role() == AccessibleRole::Button
                && item
                    .accessible_string_property(AccessibleStringProperty::Label)
                    .is_some_and(|name| name == label)
            {
                core::ops::ControlFlow::Break(item.clone())
            } else {
                core::ops::ControlFlow::Continue(())
            }
        })
        .unwrap_or_else(|| panic!("missing mobile action {label}"))
}

#[test]
fn bottom_navigation_leaves_the_actual_scroll_view_usable() {
    slint::platform::set_platform(Box::new(i_slint_backend_testing::TestingBackend::new(
        i_slint_backend_testing::TestingBackendOptions {
            mock_time: true,
            ..Default::default()
        },
    )))
    .unwrap();
    let ui = MobileWindow::new().unwrap();
    let mut labels = vec![slint::SharedString::from("Action"); 35];
    labels[0] = "Home".into();
    labels[1] = "Settings".into();
    labels[3] = "Choose folder".into();
    labels[13] = "Start sharing".into();
    ui.set_labels(std::rc::Rc::new(slint::VecModel::from(labels)).into());
    ui.set_product_name("inout".into());
    ui.set_folder("/storage/emulated/0/Download".into());
    ui.show().unwrap();
    for (width, height) in [(360., 640.), (360., 800.), (390., 844.)] {
        ui.window().set_size(slint::LogicalSize::new(width, height));
        i_slint_backend_testing::mock_elapsed_time(Duration::ZERO);
        let nav = button(&ui, "Home");
        let nav_y = nav.map_to_window(Default::default()).y;
        assert!(
            nav_y >= height - 100. && nav_y < height - 30.,
            "navigation at {nav_y} in {height}"
        );
        let choose = button(&ui, "Choose folder");
        let choose_y = choose.map_to_window(Default::default()).y;
        assert!(
            choose_y > 60. && choose_y + choose.geometry().height() < nav_y,
            "selection must be visible above navigation"
        );
        let start = button(&ui, "Start sharing");
        assert!(
            start.geometry().height() >= 44.,
            "primary action retains its touch target"
        );
    }
}
