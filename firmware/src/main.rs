#![no_main]
#![no_std]

mod keymap;
mod naginata_proc;

use defmt::info;
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_rp::flash::Flash;
use embassy_rp::gpio::{Input, Level, Output, Pull};
use embassy_rp::mode::Async;
use embassy_rp::peripherals::{DMA_CH0, USB};
use embassy_rp::usb::{Driver, InterruptHandler};
use embassy_rp::{bind_interrupts, dma};
use embassy_time::Duration;
use naginata_core::OsMode;
use panic_probe as _;
use rmk::config::{BehaviorConfig, DeviceConfig, PositionalConfig, StorageConfig};
use rmk::debounce::default_debouncer::DefaultDebouncer;
use rmk::keyboard::Keyboard;
use rmk::keyboard::combo::Combo;
use rmk::matrix::Matrix;
use rmk::types::combo::Combo as ComboConfig;
use rmk::usb::UsbTransport;
use rmk::watchdog::Rp2040Watchdog;
use rmk::{KeymapData, df, initialize_keymap_and_storage, k, run_all};

use crate::keymap::{COL, ROW};
use crate::naginata_proc::NaginataProcessor;

bind_interrupts!(struct Irqs {
    USBCTRL_IRQ => InterruptHandler<USB>;
    DMA_IRQ_0 => dma::InterruptHandler<DMA_CH0>;
});

const FLASH_SIZE: usize = 2 * 1024 * 1024;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    info!("RMK Naginata v18 (RP2040) starting...");
    let mut p = embassy_rp::init(Default::default());
    let serial_number = rmk::config::rp2040_serial_number(p.FLASH.reborrow());

    let driver = Driver::new(p.USB, Irqs);
    let flash = Flash::<Async, FLASH_SIZE>::new(p.FLASH, p.DMA_CH0, Irqs);

    // Hardware pin configuration matching eswai/kmk_naginata Raspberry_Pi_Pico/code.py:
    //   diode_orientation = COL2ROW (input = row_pins, output = col_pins)
    //   row_pins = (GP7, GP8, GP9, GP10)
    //   col_pins = (GP15, GP14, GP13, GP12, GP11, GP20, GP19, GP18, GP17, GP16)
    let row_pins = [
        Input::new(p.PIN_7, Pull::Down),
        Input::new(p.PIN_8, Pull::Down),
        Input::new(p.PIN_9, Pull::Down),
        Input::new(p.PIN_10, Pull::Down),
    ];
    let col_pins = [
        Output::new(p.PIN_15, Level::Low),
        Output::new(p.PIN_14, Level::Low),
        Output::new(p.PIN_13, Level::Low),
        Output::new(p.PIN_12, Level::Low),
        Output::new(p.PIN_11, Level::Low),
        Output::new(p.PIN_20, Level::Low),
        Output::new(p.PIN_19, Level::Low),
        Output::new(p.PIN_18, Level::Low),
        Output::new(p.PIN_17, Level::Low),
        Output::new(p.PIN_16, Level::Low),
    ];

    let device_config = DeviceConfig {
        serial_number,
        vid: 0x4c4b,
        pid: 0x4643,
        manufacturer: "RMK",
        product_name: "RMK Naginata v18",
        ..DeviceConfig::default()
    };

    let mut keymap_data = KeymapData::new(keymap::get_default_keymap());
    let mut behavior_config = BehaviorConfig::default();

    // Tri-layer: LOWER (2) + RAISE (3) -> ADJUST (4)
    behavior_config.tri_layer = Some([2, 3, 4]);

    // Combos on Layer 0 (QWERTY): H+J -> NGON (DefaultLayer 1), F+G -> NGOFF (DefaultLayer 0)
    behavior_config.combo.timeout = Duration::from_millis(100);
    behavior_config.combo.combos[0] = Some(Combo::new(ComboConfig::new([k!(H), k!(J)], df!(1), Some(0))));
    behavior_config.combo.combos[1] = Some(Combo::new(ComboConfig::new([k!(F), k!(G)], df!(0), Some(0))));

    let per_key_config = PositionalConfig::default();
    let storage_config = StorageConfig::default();
    let (keymap, mut storage) = initialize_keymap_and_storage(
        &mut keymap_data,
        flash,
        &storage_config,
        &mut behavior_config,
        &per_key_config,
    )
    .await;

    // COL2ROW = true
    let debouncer = DefaultDebouncer::new();
    let mut matrix = Matrix::<_, _, _, ROW, COL, true>::new(row_pins, col_pins, debouncer);
    let mut keyboard = Keyboard::new(&keymap);
    let mut usb_transport = UsbTransport::new(driver, device_config);
    let mut naginata_proc = NaginataProcessor::new(OsMode::Mac);
    let mut watchdog_runner = Rp2040Watchdog::default_runner(embassy_rp::watchdog::Watchdog::new(p.WATCHDOG));

    // Run RMK tasks concurrently with NaginataProcessor
    embassy_futures::join::join(
        run_all!(matrix, storage, usb_transport, keyboard, watchdog_runner),
        naginata_proc.run(),
    )
    .await;
}
