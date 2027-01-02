use color_eyre::eyre::{Result, eyre};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Error, SampleFormat};
use ctrlc;
use eframe::egui;
use std::cmp::Ordering;
use std::sync::mpsc;
use std::time::Duration;

mod app;
mod data;
mod ui;
use crate::app::App;
use crate::data::{LevelsData};



fn error(e: Error) {
    panic!("Error in input stream {:?}", e);
}

fn main() -> Result<()> {
    color_eyre::install()?;

    let (exit_tx, exit_rx) = mpsc::channel();
    ctrlc::set_handler(move || exit_tx.send(()).expect("unable to send exit signal"))
        .expect("unable to set up ctrlc handler");

    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .expect("unable to get default input device");
    println!("device: {device:?}");
    let config = device
        .default_input_config()
        .expect("unable to get default input config");
    if config.sample_format() != SampleFormat::F32 {
        panic!("unsupported sample format");
    }
    println!("config: {config:?}");

    let (levels_tx, levels_rx) = mpsc::channel();
    let stream_build_timeout = Some(Duration::from_secs(1));
    let stream = device
        .build_input_stream(
            config.into(),
            move |data, _info| _ = levels_tx.send(LevelsData::from_data(data)),
            error,
            stream_build_timeout,
        )
        .expect("unable to build input stream");
    stream.play().expect("failed to start input stream");

    println!("setup complete");

    /*
    loop {
        thread::sleep(Duration::from_millis(500));

        let levels = recv_max(&levels_rx, LevelsData::min());

        print!("\x1b[2K"); // clear line
        print!("\r"); // move cursor to beginning
        print!(
            " dbfs={:<10.5}  max={:<10.5}  rms={:<10.5}  abs_avg={:<10.5}         ",
            levels.dbfs, levels.max, levels.rms, levels.abs_avg
        );
        io::stdout().flush();
    }
    */

    // TODO: can we still do ctrlc handling while egui is blocking the main thread?
    // println!("waiting for ctrl-c ...");
    // exit_rx.recv().expect("failed to receive exit signal");
    // println!();
    // println!("exiting!");
    //
    let window_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([300.0, 30.0]),
        ..Default::default()
    };
    eframe::run_native(
        "potato",
        window_options,
        Box::new(|cc| Ok(Box::<App>::new(App::new(levels_rx)))),
        // rust complains because eframe's err type here contains a NotNull<c_void> or similar
        // which isn't Send, so we can't use the `?` mechanism unless we convert it to a Send-
        // able type
    )
    .map_err(|e| eyre!("unable to run ui: {e}"))?;

    Ok(())
}

