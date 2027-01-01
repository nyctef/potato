use std::time::Duration;
use std::sync::mpsc::channel;
use std::io;
use std::io::Write;
use ctrlc;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{InputCallbackInfo, Error, SampleFormat};
use eframe::egui;
use color_eyre::eyre::{Result, WrapErr, eyre};

fn rms(data: &[f32]) -> f32 {
    if data.is_empty() {
        return 0.0
    }

    (data.into_iter().map(|s| s * s).sum::<f32>() / data.len() as f32).sqrt()
}

fn max(data: &[f32]) -> f32 {
    // using reduce instead of .max() since f32 doesn't have Ord
    data.into_iter().copied().reduce(|acc, e| acc.max(e)).unwrap_or(0.0)
}

/// calculate amplitude in dBFS for a set of samples
/// https://en.wikipedia.org/wiki/DBFS
fn dbfs(data: &[f32]) -> f32 {
    // some (non-expert) notes on the maths:
    // - decibels are a ratio between a sample value and a reference value
    // - dBFS is a ratio between the current value and the maximum loudness
    //   possible in the format.
    //   (although there's an alternate (standard?) definition which putss
    //    0dB here as a max-loudness sine wave, so a max-loudness square
    //    wave could end up as +3dB - need to look into this some more).
    // - loudness scales with power, which scales with amplitude squared
    //   rather than plain amplitude, so we use rms rather than mean.
    // - but the fact that we still take the sqrt at the end means we end
    //   up with an average of amplitude values, which means we multiply
    //   by 2 at the end to get back to power (?) - need to try and learn
    //   this some more.
    // - -96 dBFS is roughly the accuracy level of 16-bit audio

    // small note: cpal apparently uses interleaved channels, so
    // when receiving data in eg stereo we'll get entries like
    // [L, R, L, R, ...]. this shouldn't make a huge difference
    // to the calculation except that we'll implicitly end up
    // averaging out all the channels together, which is probably
    // the right thing to do.

    (20.0f32 * rms(data).log10()).clamp(-96.0, 0.0)
}

fn abs_avg(data: &[f32]) -> f32 {
    data.into_iter().map(|&s| s.abs()).sum::<f32>() / data.len() as f32
}

fn data_callback(data: &[f32], _info: &InputCallbackInfo) {
    
    // TODO: we calculate RMS over an arbitrary short period (seems to be
    // 1024 samples atm). should probably average over a better defined
    // period like 300ms or something? and/or check peak values as well

    print!("\x1b[2K"); // clear line
    print!("\r"); // move cursor to beginning
    print!(" dbfs={:<10.5}  max={:<10.5}  rms={:<10.5}  abs_avg={:<10.5}         ", dbfs(data), max(data), rms(data), abs_avg(data));
    io::stdout().flush();
    // dbg!(data.len(), dbfs(data));
}

fn error(e: Error) {
    panic!("Error in input stream {:?}", e);
}

fn main() -> Result<()> {
    color_eyre::install()?;

    let (send_exit, recv_exit) = channel();
    ctrlc::set_handler(move || send_exit.send(()).expect("unable to send exit signal")).expect("unable to set up ctrlc handler");


    let host = cpal::default_host();
    let device = host.default_input_device().expect("unable to get default input device");
    println!("device: {device:?}");
    let config = device.default_input_config().expect("unable to get default input config");
    if config.sample_format() != SampleFormat::F32 {
        panic!("unsupported sample format");
    }
    println!("config: {config:?}");
    
    let stream_build_timeout = Some(Duration::from_secs(1));
    let stream = device.build_input_stream(config.into(), data_callback, error, stream_build_timeout)
        .expect("unable to build input stream");
    stream.play().expect("failed to start input stream");

    println!("setup complete");

    // TODO: can we still do ctrlc handling while egui is blocking the main thread?
    // println!("waiting for ctrl-c ...");
    // recv_exit.recv().expect("failed to receive exit signal");
    // println!();
    // println!("exiting!");
    //
    let window_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([300.0, 30.0]),
        ..Default::default()
    };
    eframe::run_native("potato",
        window_options,
        Box::new(|cc| {
            Ok(Box::<App>::default())
    }),
    // rust complains because eframe's err type here contains a NotNull<c_void> or similar
    // which isn't Send, so we can't use the `?` mechanism unless we convert it to a Send-
    // able type
    ).map_err(|e| eyre!("unable to run ui: {e}"))?;

    Ok(())
}

struct App {}

impl Default for App {
    fn default() -> Self { Self {} }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("hello");
        });
    }
}

