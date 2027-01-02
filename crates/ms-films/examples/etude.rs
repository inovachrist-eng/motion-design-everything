//! Reads a picture without the program: `cargo run --release -p ms-films --example etude -- PROJECT '{"path":"medias/a.jpg"}'`

fn main() {
    let mut a = std::env::args().skip(1);
    let (Some(dir), Some(ask)) = (a.next(), a.next()) else {
        eprintln!("etude PROJECT ASK.json");
        std::process::exit(2);
    };
    let ask = serde_json::from_str(&ask).expect("the request does not read");
    let start = std::time::Instant::now();
    match ms_films::study::study(std::path::Path::new(&dir), &ask) {
        Ok(s) => println!(
            "{} ms, covers {}, {} outlines, {} points, {} triangles, {:?}, {:?}, {:?}",
            start.elapsed().as_millis(),
            s.covers,
            s.outlines.len(),
            s.mesh.points.len(),
            s.mesh.triangles.len(),
            s.palette,
            s.quiet,
            s.said
        ),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
