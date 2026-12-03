use std::{
    error::Error,
    fs::File,
    io::{BufReader, Error as IoError},
    path::Path,
    time::{Duration, Instant},
};

use rodio::{Decoder, DeviceSinkBuilder, Player, Source, source::Zero};

fn decode(path: &Path, format: &str) -> Result<Decoder<BufReader<File>>, Box<dyn Error>> {
    let file = File::open(path)?;
    let size = file.metadata()?.len();
    Ok(Decoder::builder()
        .with_data(BufReader::new(file))
        .with_byte_len(size)
        .with_seekable(true)
        .with_gapless(false)
        .with_hint(format)
        .build()?)
}

fn amplitude(samples: impl Iterator<Item = f32>, count: usize) -> Result<f32, IoError> {
    let (read, sum) = samples.take(count).fold((0, 0.0), |(read, sum), sample| {
        (read + 1, sum + sample.abs())
    });
    if read != count || count == 0 {
        return Err(IoError::other("Ventana de audio incompleta"));
    }
    Ok(sum / count as f32)
}

fn probe(path: &Path, format: &str) -> Result<(), Box<dyn Error>> {
    let mut source = decode(path, format)?;
    let duration = source.total_duration();
    let rate = source.sample_rate().get();
    let channels = source.channels().get();
    let second = rate as usize * channels as usize;
    let window = second / 20;
    let start = amplitude(&mut source, window)?;
    let linear = amplitude(source.by_ref().skip(second * 2 - window), window)?;
    println!(
        "{format}: {rate} Hz, {channels} ch; duración {duration:?}; inicio {start:.4}, tono lineal {linear:.4}"
    );
    if start >= 0.01 || linear <= 0.03 {
        return Err(IoError::other("La decodificación lineal no coincide con el fixture").into());
    }
    search(&mut decode(path, format)?, format, window)
}

fn search(source: &mut impl Source, format: &str, window: usize) -> Result<(), Box<dyn Error>> {
    for (ms, tone) in [(2000, true), (3500, false), (1500, true), (200, false)] {
        let result = source.try_seek(Duration::from_millis(ms));
        let average = amplitude(&mut *source, window)?;
        println!("  seek {ms} ms: {result:?}, amplitud {average:.4}");
        if format == "mp3" {
            println!("  MP3: diagnóstico; búsqueda desactivada en la aplicación");
            return Ok(());
        }
        result?;
        if (tone && average <= 0.03) || (!tone && average >= 0.01) {
            return Err(IoError::other("El seek no alcanzó el tramo esperado").into());
        }
    }
    Ok(())
}

fn output() -> Result<(), Box<dyn Error>> {
    let mut output = DeviceSinkBuilder::open_default_sink()?;
    output.log_on_drop(false);
    let player = Player::connect_new(output.mixer());
    let zero = Zero::new(
        output.config().channel_count(),
        output.config().sample_rate(),
    );
    player.append(zero.take_duration(Duration::from_millis(300)));
    let deadline = Instant::now() + Duration::from_secs(3);
    while player.get_pos() < Duration::from_millis(50) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    if player.get_pos() < Duration::from_millis(50) {
        return Err(IoError::other("El dispositivo no consumió las muestras silenciosas").into());
    }
    println!(
        "Salida: dispositivo predeterminado abrió y consumió PCM silencioso; posición {:?}",
        player.get_pos()
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::args_os().nth(1).ok_or_else(|| {
        IoError::other("Uso: cargo run --example audio_spike -- <fixtures generados> [--output]")
    })?;
    let mut failed = false;
    for extension in ["mp3", "flac", "wav", "ogg", "m4a", "aac"] {
        if let Err(error) = probe(
            &Path::new(&folder).join(format!("fixture.{extension}")),
            extension,
        ) {
            println!("{extension}: {error}");
            failed = true;
        }
    }
    if std::env::args_os()
        .nth(2)
        .is_some_and(|arg| arg == "--output")
    {
        output()?;
    }
    if failed {
        Err(IoError::other("Hay formatos con compatibilidad incompleta").into())
    } else {
        Ok(())
    }
}
