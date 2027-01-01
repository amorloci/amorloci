mod ring;
mod terrain;
mod three_mf;

use clap::{Arg, Command, arg, value_parser};
use std::{error::Error, fs, path::PathBuf, process::ExitCode};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

struct Args {
    lat: f64,
    lon: f64,
    zoom: f64,
    rotation: f64,
    diameter: f64,
    output: PathBuf,
}

impl Args {
    fn parse() -> Self {
        let number = |flag: Arg| {
            flag.value_parser(value_parser!(f64))
                .allow_negative_numbers(true)
        };
        let mut args = Command::new("amorloci")
            .version(env!("CARGO_PKG_VERSION"))
            .about(env!("CARGO_PKG_DESCRIPTION"))
            .arg(number(arg!(--lat <LAT> "Centre latitude in decimal degrees, north positive")).required(true))
            .arg(number(arg!(--lon <LON> "Centre longitude in decimal degrees, east positive")).required(true))
            .arg(number(arg!(--zoom <ZOOM> "Crop zoom (2–16, fractional values welcome)")).default_value("12"))
            .arg(number(arg!(--rotation <DEGREES> "Clockwise crop rotation in degrees, measured from east")).default_value("0"))
            .arg(number(arg!(--diameter <MM> "Inside diameter in millimetres (14–23)")).default_value("17.7"))
            .arg(arg!(-o --output <PATH> "Output 3MF path").value_parser(value_parser!(PathBuf)).default_value("ridge.3mf"))
            .get_matches();

        Self {
            lat: args.remove_one("lat").expect("required latitude"),
            lon: args.remove_one("lon").expect("required longitude"),
            zoom: args.remove_one("zoom").expect("default zoom"),
            rotation: args.remove_one("rotation").expect("default rotation"),
            diameter: args.remove_one("diameter").expect("default diameter"),
            output: args.remove_one("output").expect("default output path"),
        }
    }
}

fn run(args: Args) -> Result<()> {
    for (name, value, min, max) in [
        ("latitude", args.lat, -85.051_128_78, 85.051_128_78),
        ("longitude", args.lon, -180.0, 180.0),
        ("zoom", args.zoom, 2.0, 16.0),
        ("inside diameter", args.diameter, 14.0, 23.0),
    ] {
        if !(min..=max).contains(&value) {
            return Err(format!("{name} must be between {min} and {max}").into());
        }
    }
    if !args.rotation.is_finite() {
        return Err("rotation must be finite".into());
    }

    let elevations = terrain::sample(args.lat, args.lon, args.zoom, args.rotation)?;
    let mesh = ring::ridge(args.diameter, &elevations);
    let package = three_mf::encode(&mesh)?;
    fs::write(&args.output, package)
        .map_err(|error| format!("could not write {} ({error})", args.output.display()))?;
    println!("Wrote {}", args.output.display());
    Ok(())
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("amorloci: {error}");
            ExitCode::FAILURE
        }
    }
}
