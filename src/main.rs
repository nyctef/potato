use std::time::Duration;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{InputCallbackInfo, Error};

fn data_callback(data: &[f32], info: &InputCallbackInfo) {
    // TODO
}

fn error(e: Error) {
    panic!("Error in input stream {:?}", e);
}

fn main() {
    let host = cpal::default_host();
    let device = host.default_input_device().expect("unable to get default input device");
    let config = device.default_input_config().expect("unable to get default input config");
    let stream_build_timeout = Some(Duration::from_secs(1));
    let stream = device.build_input_stream(config.into(), data_callback, error, stream_build_timeout)
        .expect("unable to build input stream");

    println!("setup complete");
}
