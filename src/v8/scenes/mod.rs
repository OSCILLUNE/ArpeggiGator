//! Procedural LCD Scenes for ArpeggiGator v0.0.8.1 (160x136 viewport).
//!
//! All scenes strictly adhere to `#![no_std]`, bounded execution, zero allocations,
//! deterministic O(1) rendering, and UI-thread only safety.

pub trait Canvas {
    fn rect(&mut self, color: u32, x: i32, y: i32, w: i32, h: i32);
}

pub const WIDTH: i32 = 160;
pub const HEIGHT: i32 = 136;

pub mod acordator_scene;
pub mod autokrator_scene;
pub mod rotator_scene;
pub mod trex_scene;
pub mod bombardino_scene;
