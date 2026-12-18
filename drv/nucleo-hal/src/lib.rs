// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! This is a minimal extraction of the upstream STM32H7 HAL used by hubris.
//!
//! Normally, you'd either use the HAL from the hubris project (if supported),
//! or you'd provide your own HAL. This is just a demo.

#![no_std]

use stm32h7::stm32h753 as device;

/// A GPIO port.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Port {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
}

impl Port {
    /// Returns this port's registers. Every port has the same layout as GPIOA.
    fn registers(self) -> &'static device::gpioa::RegisterBlock {
        let ptr = match self {
            Port::A => device::GPIOA::ptr(),
            Port::B => device::GPIOB::ptr(),
            Port::C => device::GPIOC::ptr(),
            Port::D => device::GPIOD::ptr(),
            Port::E => device::GPIOE::ptr(),
            Port::F => device::GPIOF::ptr(),
            Port::G => device::GPIOG::ptr(),
            Port::H => device::GPIOH::ptr(),
            Port::I => device::GPIOI::ptr(),
            Port::J => device::GPIOJ::ptr(),
            Port::K => device::GPIOK::ptr(),
        };
        // SAFETY: The PAC's pointer is valid for the life of the program, and
        // the module docs require that the task has this peripheral mapped.
        unsafe { &*ptr }
    }
}

/// A pin configured as a push-pull output.
pub struct OutputPin {
    port: Port,
    pin: u8,
}

impl OutputPin {
    /// Turns on the port's clock, and makes the pin an output, driven low.
    ///
    /// Panics if `pin` is greater than 15.
    pub fn new(port: Port, pin: u8) -> Self {
        assert!(pin < 16, "GPIO pin {pin} doesn't exist");

        // SAFETY: As for `Port::registers`.
        let rcc = unsafe { &*device::RCC::ptr() };
        // AHB4ENR has one clock enable bit per port, from GPIOA in bit 0.
        rcc.ahb4enr.modify(|r, w| {
            // SAFETY: Any combination of these bits is valid.
            unsafe { w.bits(r.bits() | 1 << port as u32) }
        });
        // The port's registers can't be written until the clock is on.
        cortex_m::asm::dmb();

        let this = Self { port, pin };
        this.set_low();

        let gpio = port.registers();
        // MODER has two bits per pin, and 0b01 means "output".
        let shift = u32::from(pin) * 2;
        gpio.moder.modify(|r, w| {
            let moder = (r.bits() & !(0b11 << shift)) | (0b01 << shift);
            // SAFETY:  Any value is valid in MODER.
            unsafe { w.bits(moder) }
        });
        this
    }

    /// Drives the pin high.
    pub fn set_high(&self) {
        // SAFETY: Writing to BSRR only affects the bits that are set.
        self.port
            .registers()
            .bsrr
            .write(|w| unsafe { w.bits(1 << self.pin) });
    }

    /// Drives the pin low.
    pub fn set_low(&self) {
        // The upper 16 bits of BSRR reset the pins.
        // SAFETY: Writing to BSRR only affects the bits that are set.
        self.port
            .registers()
            .bsrr
            .write(|w| unsafe { w.bits(1 << (self.pin + 16)) });
    }

    /// Drives the pin to the opposite of what it's driven to now.
    pub fn toggle(&self) {
        let odr = self.port.registers().odr.read().bits();
        if odr & (1 << self.pin) == 0 {
            self.set_high();
        } else {
            self.set_low();
        }
    }
}
