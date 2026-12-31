use std::time::Duration;
use std::thread;
use std::sync::mpsc::channel;
use ctrlc;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{InputCallbackInfo, Error, SampleFormat};

/// calculate amplitude in dBFS for a set of samples
/// https://en.wikipedia.org/wiki/DBFS
fn dbfs(data: &[f32]) -> f32 {
    let rms = data.into_iter().map(|s| s * s).sum::<f32>().sqrt();

    // f32 sample format is in the range -1..=1 so we should
    // now have a number in 0..=1
    // 
    // -96 dBFS is roughly the accuracy level of 16-bit audio
    (20.0f32 * rms.log10()).clamp(-96.0, 0.0)
}

fn data_callback(data: &[f32], _info: &InputCallbackInfo) {
    dbg!(data.len(), dbfs(data));
}

fn error(e: Error) {
    panic!("Error in input stream {:?}", e);
}

fn main() {
    let (send_exit, recv_exit) = channel();
    ctrlc::set_handler(move || send_exit.send(()).expect("unable to send exit signal")).expect("unable to set up ctrlc handler");


    let host = cpal::default_host();
    let device = host.default_input_device().expect("unable to get default input device");
    println!("device: {device:?}");
    let config = device.default_input_config().expect("unable to get default input config");
    if config.sample_format() != SampleFormat::F32 {
        panic!("unsupported sample format");
    }
    
    let stream_build_timeout = Some(Duration::from_secs(1));
    let stream = device.build_input_stream(config.into(), data_callback, error, stream_build_timeout)
        .expect("unable to build input stream");
    stream.play().expect("failed to start input stream");

    println!("setup complete");

    println!("waiting for ctrl-c ...");
    recv_exit.recv().expect("failed to receive exit signal");
    println!("exiting!");
}
