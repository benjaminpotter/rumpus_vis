use crate::*;
use bevy::prelude::*;
use bevy_console::{AddConsoleCommand, ConsoleCommand, ConsolePlugin};
use clap::{Parser, ValueEnum};

pub struct ToolPlugin;

impl Plugin for ToolPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ConsolePlugin);
        app.add_console_command::<Control, _>(control_command);
        app.add_console_command::<Load, _>(load_command);
    }
}

/// Control the simulation
#[derive(Parser, ConsoleCommand, Clone)]
#[command(name = "c")]
struct Control {
    command: ControlCommand,
}

#[derive(ValueEnum, Clone)]
enum ControlCommand {
    Play,
    Pause,
    Step,
}

fn control_command(mut log: ConsoleCommand<Control>, mut writer: EventWriter<StepEvent>) {
    if let Some(Ok(control)) = log.take() {
        match control.command {
            ControlCommand::Play => todo!(),
            ControlCommand::Pause => todo!(),
            ControlCommand::Step => {
                writer.write_default();
            }
        }
    }
}

#[derive(Parser, ConsoleCommand, Clone)]
#[command(name = "load")]
struct Load {
    path: String,
}

fn load_command(mut log: ConsoleCommand<Load>, mut writer: EventWriter<LoadEvent>) {
    if let Some(Ok(control)) = log.take() {
        writer.write(LoadEvent { path: control.path });
    }
}
