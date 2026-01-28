use gtk4::prelude::*;
use gtk4::{ApplicationWindow, Box, Label, Orientation, ProgressBar, ScrolledWindow};
use glib;
use std::cell::RefCell;
use std::rc::Rc;
use crate::monitor::SystemMonitor;

pub fn create_ui(_window: &ApplicationWindow) -> Box {
    let main_box = Box::new(Orientation::Vertical, 10);
    main_box.set_margin_top(20);
    main_box.set_margin_bottom(20);
    main_box.set_margin_start(20);
    main_box.set_margin_end(20);

    let title = Label::new(Some("System Monitor - Real Time"));
    title.add_css_class("title-1");
    main_box.append(&title);

    let temp_section = create_section("CPU Temperature");
    let temp_label = Label::new(Some("Loading..."));
    temp_label.set_halign(gtk4::Align::Start);
    temp_section.append(&temp_label);

    let memory_section = create_section("Memory");
    let memory_label = Label::new(Some("Loading..."));
    memory_label.set_halign(gtk4::Align::Start);
    let memory_bar = ProgressBar::new();
    memory_bar.set_show_text(true);
    memory_section.append(&memory_label);
    memory_section.append(&memory_bar);

    let swap_section = create_section("Swap");
    let swap_label = Label::new(Some("Loading..."));
    swap_label.set_halign(gtk4::Align::Start);
    swap_section.append(&swap_label);

    let process_section = create_section("Processes");
    let process_label = Label::new(Some("Loading..."));
    process_label.set_halign(gtk4::Align::Start);
    process_section.append(&process_label);

    let scrolled = ScrolledWindow::new();
    let content_box = Box::new(Orientation::Vertical, 15);
    content_box.append(&temp_section);
    content_box.append(&memory_section);
    content_box.append(&swap_section);
    content_box.append(&process_section);
    scrolled.set_child(Some(&content_box));
    scrolled.set_vexpand(true);

    main_box.append(&scrolled);

    let monitor = Rc::new(RefCell::new(SystemMonitor::new()));

    let temp_label_clone = temp_label.clone();
    let memory_label_clone = memory_label.clone();
    let memory_bar_clone = memory_bar.clone();
    let swap_label_clone = swap_label.clone();
    let process_label_clone = process_label.clone();
    let monitor_clone = monitor.clone();

    glib::timeout_add_seconds_local(2, move || {
        let data = monitor_clone.borrow_mut().refresh_data();

        if data.cpu_temp.is_empty() {
            temp_label_clone.set_text("No temperature sensors available\nTry running with sudo");
        } else {
            let temp_text = data.cpu_temp
                .iter()
                .map(|(name, temp)| format!("{}: {:.1}°C", name, temp))
                .collect::<Vec<_>>()
                .join("\n");
            temp_label_clone.set_text(&temp_text);
        }

        let mem_text = format!(
            "Total: {:.2} GB\nUsed: {:.2} GB\nFree: {:.2} GB\nUsage: {:.1}%",
            data.total_memory,
            data.used_memory,
            data.total_memory - data.used_memory,
            data.memory_percent
        );
        memory_label_clone.set_text(&mem_text);
        memory_bar_clone.set_fraction(data.memory_percent / 100.0);
        memory_bar_clone.set_text(Some(&format!("{:.1}%", data.memory_percent)));

        let swap_text = format!(
            "Total: {:.2} GB\nUsed: {:.2} GB",
            data.total_swap,
            data.used_swap
        );
        swap_label_clone.set_text(&swap_text);

        let process_text = format!("Total processes: {}", data.process_count);
        process_label_clone.set_text(&process_text);

        glib::ControlFlow::Continue
    });

    main_box
}

fn create_section(title: &str) -> Box {
    let section = Box::new(Orientation::Vertical, 8);

    let title_label = Label::new(Some(title));
    title_label.add_css_class("title-3");
    title_label.set_halign(gtk4::Align::Start);

    let separator = gtk4::Separator::new(Orientation::Horizontal);

    section.append(&title_label);
    section.append(&separator);

    section
}