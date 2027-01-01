use color_eyre::eyre::{Result, WrapErr, eyre};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Error, InputCallbackInfo, SampleFormat};
use ctrlc;
use eframe::egui;
use std::cmp::Ordering;
use std::io;
use std::io::Write;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn rms(data: &[f32]) -> f32 {
    if data.is_empty() {
        return 0.0;
    }

    (data.into_iter().map(|s| s * s).sum::<f32>() / data.len() as f32).sqrt()
}

fn max(data: &[f32]) -> f32 {
    // using reduce instead of .max() since f32 doesn't have Ord
    data.into_iter()
        .copied()
        .reduce(|acc, e| acc.max(e))
        .unwrap_or(0.0)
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

fn recv_max<T>(rx: &mpsc::Receiver<T>, min_value: T) -> T
where
    T: PartialOrd,
{
    let mut result = min_value;
    while let Ok(x) = rx.try_recv() {
        if x.partial_cmp(&result) == Some(Ordering::Greater) {
            result = x
        }
    }
    result
}

#[derive(Debug, PartialEq, PartialOrd)]
struct LevelsData {
    dbfs: f32,
    max: f32,
    rms: f32,
    abs_avg: f32,
}

impl LevelsData {
    pub fn from_data(data: &[f32]) -> Self {
        Self {
            dbfs: dbfs(data),
            max: max(data),
            rms: rms(data),
            abs_avg: abs_avg(data),
        }
    }

    pub fn min() -> Self {
        Self {
            dbfs: f32::NEG_INFINITY,
            max: f32::NEG_INFINITY,
            rms: f32::NEG_INFINITY,
            abs_avg: f32::NEG_INFINITY,
        }
    }
}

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
            move |data, _info| levels_tx.send(LevelsData::from_data(data)).unwrap(),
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

struct App {
    levels_rx: mpsc::Receiver<LevelsData>,
}

impl App {
    fn new(levels_rx: mpsc::Receiver<LevelsData>) -> Self {
        Self { levels_rx }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.request_repaint();
            let p = ui.painter();
            let levels = recv_max(&self.levels_rx, LevelsData::min());
            // TODO: available_size can be infinite: deal with that case sensibly
            let bounds = egui::Rect::from_min_size(egui::Pos2::ZERO, ui.available_size());
            let zero = bounds.with_max_x(0.0);
            let t = 1.0 - (-levels.dbfs / 96.0);
            let rect = zero.lerp_towards(&bounds, t);
            p.rect_filled(rect, 0, egui::Color32::RED);
        });
    }
}
