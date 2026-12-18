// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Blinks the Nucleo board's three LEDs in turn.

#![no_std]
#![no_main]

use drv_nucleo_hal::{OutputPin, Port};

/// How long each LED stays on, in milliseconds.
const STEP_MS: u64 = 250;

#[unsafe(export_name = "main")]
fn main() -> ! {
    // Green (LD1), yellow (LD2) and red (LD3).
    let leds = [
        OutputPin::new(Port::B, 0),
        OutputPin::new(Port::E, 1),
        OutputPin::new(Port::B, 14),
    ];

    loop {
        for led in &leds {
            led.set_high();
            userlib::hl::sleep_for(STEP_MS);
            led.set_low();
        }
    }
}
