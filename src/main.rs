use qrcode::{QrCode, render::unicode};
use std::env;
use std::io::{self, IsTerminal, Read};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = if io::stdin().is_terminal() {
        let args: Vec<String> = env::args().skip(1).collect();
        if args.is_empty() {
            eprintln!("usage: qr [TEXT]   or   echo TEXT | qr");
            std::process::exit(1);
        }
        args.join(" ")
    } else {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf)?;
        buf.trim_end_matches(&['\r', '\n'][..]).to_owned()
    };

    if input.is_empty() {
        eprintln!("input is empty");
        std::process::exit(1);
    }

    let code = QrCode::new(input.as_bytes())?;
    let image = code
        .render::<unicode::Dense1x2>()
        .dark_color(unicode::Dense1x2::Light)
        .light_color(unicode::Dense1x2::Dark)
        .build();

    println!("{image}");
    Ok(())
}
