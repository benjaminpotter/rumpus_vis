use crate::*;
use bevy::prelude::*;

pub struct ControlPlugin;

impl Plugin for ControlPlugin {
    fn build(&self, app: &mut App) {
        app.add_event::<StepEvent>();
        app.add_event::<LoadEvent>();
        app.add_systems(Update, handle_load_event);
    }
}

#[derive(Event, Default)]
pub struct StepEvent;

#[derive(Event)]
pub struct LoadEvent {
    pub path: String,
}

fn handle_load_event(mut reader: EventReader<LoadEvent>, asset_server: Res<AssetServer>) {
    for event in reader.read() {
        let bag_handle: Handle<Bag> = asset_server.load(&event.path);
        info!(path = &event.path, "handled load event");
    }
}
