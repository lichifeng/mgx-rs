use clap::Parser;
use mgx::Lang;
use std::fs;
use std::path::PathBuf;
use std::time::UNIX_EPOCH;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// Path to the record file. Only AoK(.mgl)/AoC(.mgx)/UP1.5(.mgz) are supported.
    record_path: PathBuf,

    /// Generate a map image as a .png image.   
    /// Rotated 45° counterclockwise and change height to 50% to get a in-game look.
    #[arg(short = 'm')]
    map: Option<PathBuf>,

    /// Dump game info into a JSON string.
    #[arg(short = 'j', long)]
    json: bool,

    /// Use Chinese language for output
    #[arg(long)]
    zh: bool,

    /// Dump header section to specified file
    #[arg(long)]
    header: Option<PathBuf>,

    /// Dump body section to specified file
    #[arg(long)]
    body: Option<PathBuf>,
}

fn fail(message: impl std::fmt::Display) -> ! {
    eprintln!("Error: {}", message);
    std::process::exit(1);
}

fn main() {
    let cli = Cli::parse();
    let path = cli.record_path.as_path();

    let buffer = fs::read(path).unwrap_or_else(|e| fail(format!("opening {}: {}", path.display(), e)));

    // Get file metadata. A missing timestamp must not abort parsing.
    let filename =
        path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_else(|| path.display().to_string());
    let last_modified = fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |duration| duration.as_millis());

    let mut rec = mgx::Record::new(filename, buffer.len(), last_modified);
    let mut parser = mgx::Parser::new(buffer).unwrap_or_else(|e| fail(e));

    if let Some(header_path) = cli.header.as_ref() {
        parser.dump_header(header_path).unwrap_or_else(|e| fail(format!("dumping header: {}", e)));
    }

    if let Some(body_path) = cli.body.as_ref() {
        parser.dump_body(body_path).unwrap_or_else(|e| fail(format!("dumping body: {}", e)));
    }

    parser.parse_to(&mut rec).unwrap_or_else(|e| fail(e));

    if let Some(map_path) = cli.map.as_ref() {
        mgx::draw_map(&rec, &parser, map_path).unwrap_or_else(|e| fail(e));
    }

    rec.translate(if cli.zh { Lang::Zh } else { Lang::En });

    // Print JSON if -j/--json flag is set
    if cli.json {
        rec.convert_encoding();
        match rec.to_json() {
            Ok(json) => println!("{}", json),
            Err(e) => fail(format!("generating JSON output: {}", e)),
        }
    } else {
        println!("Filename: {}", rec.filename);
        println!("   Speed: {}", rec.speed.unwrap_or_else(|| "N/A".to_string()));
        println!(" Version: {}", rec.ver.as_ref().map_or_else(|| "Unknown".to_string(), |v| format!("{:?}", v)));
        println!(
            " Matchup: {}",
            rec.matchup.unwrap_or_default().iter().map(|t| t.to_string()).collect::<Vec<_>>().join("v")
        );
        println!(
            "Duration: {:02}:{:02}:{:02}",
            rec.duration / 1000 / 60 / 60,
            (rec.duration / 1000 / 60) % 60,
            (rec.duration / 1000) % 60
        );
        println!("    GUID: {}", rec.guid.unwrap_or_else(|| "N/A".to_string()));
    }
}
