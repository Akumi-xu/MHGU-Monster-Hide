#![no_std]

//! MHGU 1.4.0, Recomp. L + Left / Right toggles one of two large monsters.
//! Never edit sFestaUnit. Its +0x88/+0x8c fields are the head and tail of
//! group 4, a linked list shared by large monsters and small enemies.

extern crate alloc;

use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use forge::input::Button;
use forge::log::prelude::*;
use forge::mt::object::MtObject;
use forge::singleton::SingletonManager;

#[path = "../../_shared/monster_hotkeys.rs"]
mod hotkeys;
#[path = "../../_shared/monster_target.rs"]
mod monster_target;
use monster_target::{Target, guest_object};

const DEFAULT_HOTKEYS: [u32; 2] = [
    hotkeys::binding(Button::Left, hotkeys::bit(Button::L)),
    hotkeys::binding(Button::Right, hotkeys::bit(Button::L)),
];
static HOTKEYS: [AtomicU32; 2] = [
    AtomicU32::new(DEFAULT_HOTKEYS[0]),
    AtomicU32::new(DEFAULT_HOTKEYS[1]),
];

// GU 0xe07640 tests (flags & 0x407) == 0x402 for the per-unit update.
// Bits 10 and 11 control ticking and drawing. Never alter the life state,
// scale, list links, or the destruction path.
const UPDATE: u8 = 0x04;
const DRAW: u8 = 0x08;

#[derive(Clone, Copy)]
struct Hidden {
    target: Target,
    zone: u8,
    draw: u8,
}

// Only the serial frame callback reads/writes this array. Never keep a
// borrowed pointer across callbacks or write through a stale slot.
static mut HIDDEN: [Option<Hidden>; 2] = [None; 2];

unsafe fn read<T: Copy>(addr: u32) -> T {
    read_volatile(addr as *const T)
}

unsafe fn freeze(mut entry: Hidden) -> Hidden {
    let p = entry.target.actor;
    let flags = read::<u8>(p + 0xd);
    if flags & (UPDATE | DRAW) != 0 {
        entry.draw |= flags & DRAW;
        write_volatile((p + 0xd) as *mut u8, flags & !(UPDATE | DRAW));
    }
    entry
}

unsafe fn show(entry: Hidden, zone: u8) {
    let p = entry.target.actor;
    // The game owns visibility on the far side of an area transition.
    let draw = if entry.zone == zone { entry.draw } else { 0 };
    let flags = read::<u8>(p + 0xd);
    write_volatile((p + 0xd) as *mut u8, flags | UPDATE | draw);
    info!("[hide] SHOWN id={} actor={:08X}", entry.target.net_id, p);
}

unsafe fn update() {
    let manager = SingletonManager::get_by_name("sEnemy")
        .map_or(0, |obj| obj as *const MtObject as u32);
    let previous = HIDDEN;
    HIDDEN = [None; 2];
    if !guest_object(manager) { return; }
    let base = forge::mem::text_addr();
    let quest = read::<u32>(base + 0x188ad90);
    let game = read::<u32>(base + 0x188ca48);
    let zone = if guest_object(game) { read::<u8>(game + 0x49) } else { 255 };
    let active = zone != 255 && guest_object(quest) && read::<u8>(quest + 0x50) == 2;
    let mut next = [None; 2];
    let mut first = None;
    let mut slot = 0;
    for i in 0..10 {
        let actor = read::<u32>(manager + 0x1c + 4 * i);
        let Some(target) = monster_target::large(actor) else { continue };
        if first == Some(actor) { continue; }
        if slot == 0 { first = Some(actor); }
        let prior = previous.iter().flatten().find(|h| h.target == target).copied();
        let playable = slot < 2 && active && read::<i32>(actor + 0x17b0) > 0;
        let pressed = playable && hotkeys::is_pressed(HOTKEYS[slot].load(Relaxed));
        if let Some(entry) = prior {
            if !playable || pressed || entry.zone != zone {
                show(entry, zone);
            } else {
                next[slot] = Some(freeze(entry));
            }
        } else if pressed && read::<u8>(actor + 0xd) & UPDATE != 0 {
            next[slot] = Some(freeze(Hidden { target, zone, draw: 0 }));
            info!("[hide] slot {} HIDDEN id={} actor={:08X}", slot, target.net_id, actor);
        }
        slot += 1;
    }
    HIDDEN = next;
}

#[forge::entry]
fn main() {
    let configured = hotkeys::load(
        "monster_hide.ini",
        ["ToggleMonster1", "ToggleMonster2"],
        DEFAULT_HOTKEYS,
    );
    for (hotkey, value) in HOTKEYS.iter().zip(configured) {
        hotkey.store(value, Relaxed);
    }
    info!("[hide] monster_hide v{} loaded", env!("CARGO_PKG_VERSION"));
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onUpdate() {
    unsafe { update() };
}
