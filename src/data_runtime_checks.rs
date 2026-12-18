//! Persistence checks shared by the exported-application release fixture.
use crate::app_data::{AppData, decode_records};
use crate::model::Project;
use gtk::prelude::*;

fn descendants(root: &gtk::Widget) -> Vec<gtk::Widget> {
    let mut pending = vec![root.clone()];
    let mut all = vec![];
    while let Some(widget) = pending.pop() {
        let mut child = widget.first_child();
        while let Some(next) = child {
            child = next.next_sibling();
            pending.push(next);
        }
        all.push(widget);
    }
    all
}

pub fn verify_export(window: &gtk::Window, project: &Project, phase: &str) {
    assert!(
        std::env::var_os("FORMA_APP_DATA_DIR").is_some(),
        "persistent export checks require isolated FORMA_APP_DATA_DIR"
    );
    assert!(
        matches!(phase, "write" | "read"),
        "unknown persistence check phase"
    );
    let (page_index, node_index, node) = project
        .pages
        .iter()
        .enumerate()
        .find_map(|(page, graph)| {
            graph
                .nodes
                .iter()
                .enumerate()
                .find(|(_, node)| node.kind == 28)
                .map(|(index, node)| (page, index, node))
        })
        .expect("export fixture must contain a Record list");
    let marker = "Forma persistent export marker";
    let persisted =
        AppData::open(&project.data_id, &project.variables, false).expect("export data must load");
    let before = decode_records(&persisted.get(&node.config.variable).unwrap()).unwrap();
    if phase == "write" && !before.iter().any(|record| record.text == marker) {
        let widgets = descendants(window.upcast_ref());
        let input = widgets
            .iter()
            .find(|widget| {
                widget.widget_name() == format!("forma-record-input-{page_index}-{node_index}")
            })
            .unwrap()
            .clone()
            .downcast::<gtk::Entry>()
            .unwrap();
        let add = widgets
            .iter()
            .find(|widget| {
                widget.widget_name() == format!("forma-record-add-{page_index}-{node_index}")
            })
            .unwrap()
            .clone()
            .downcast::<gtk::Button>()
            .unwrap();
        input.set_text(marker);
        add.emit_clicked();
        assert!(
            input.text().is_empty(),
            "accepted record input clears after save"
        );
    }
    let persisted = AppData::open(&project.data_id, &project.variables, false)
        .expect("saved export data must reload");
    let records = decode_records(&persisted.get(&node.config.variable).unwrap()).unwrap();
    assert_eq!(
        records
            .iter()
            .filter(|record| record.text == marker)
            .count(),
        1,
        "exported records must survive a separate process run exactly once"
    );
    let widgets = descendants(window.upcast_ref());
    assert!(
        widgets
            .iter()
            .filter_map(|widget| widget.downcast_ref::<gtk::Entry>())
            .any(|entry| entry.text() == marker),
        "persisted value must appear in actual GTK controls"
    );
    println!("EXPORTED PERSISTENT DATA OK {phase}");
}
