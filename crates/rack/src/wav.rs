use std::io::{self, Write};
use std::path::Path;

/// Mono PCM with 16 or 24 bits.
pub fn write(path: &Path, rate: u32, bits: u16, samples: &[f32]) -> io::Result<()> {
    let mut out = io::BufWriter::new(std::fs::File::create(path)?);
    encode(&mut out, rate, bits, samples)?;
    out.flush()
}

fn encode(out: &mut impl Write, rate: u32, bits: u16, samples: &[f32]) -> io::Result<()> {
    let width = bits as u32 / 8;
    let bytes = samples.len() as u32 * width;
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + bytes).to_le_bytes())?;
    out.write_all(b"WAVEfmt ")?;
    out.write_all(&16u32.to_le_bytes())?;
    out.write_all(&1u16.to_le_bytes())?;
    out.write_all(&1u16.to_le_bytes())?;
    out.write_all(&rate.to_le_bytes())?;
    out.write_all(&(rate * width).to_le_bytes())?;
    out.write_all(&(width as u16).to_le_bytes())?;
    out.write_all(&bits.to_le_bytes())?;
    out.write_all(b"data")?;
    out.write_all(&bytes.to_le_bytes())?;
    let full = ((1u32 << (bits - 1)) - 1) as f32;
    for s in samples {
        let value = (s.clamp(-1.0, 1.0) * full).round() as i32;
        out.write_all(&value.to_le_bytes()[..width as usize])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(bits: u16, samples: &[f32]) -> Vec<u8> {
        let mut out = vec![];
        encode(&mut out, 48000, bits, samples).unwrap();
        out
    }

    fn number(bytes: &[u8]) -> u32 {
        bytes.iter().rev().fold(0, |n, b| n << 8 | *b as u32)
    }

    #[test]
    fn the_header_fits_the_sample_size() {
        for (bits, width) in [(16, 2), (24, 3)] {
            let wav = file(bits, &[0.0; 5]);
            assert_eq!(wav.len(), 44 + 5 * width);
            assert_eq!(
                (&wav[..4], &wav[8..16], &wav[36..40]),
                (&b"RIFF"[..], &b"WAVEfmt "[..], &b"data"[..])
            );
            assert_eq!(number(&wav[4..8]) as usize, wav.len() - 8);
            // PCM, one channel
            assert_eq!((number(&wav[20..22]), number(&wav[22..24])), (1, 1));
            assert_eq!((number(&wav[24..28]), number(&wav[28..32])), (48000, 48000 * width as u32));
            assert_eq!((number(&wav[32..34]), number(&wav[34..36])), (width as u32, bits as u32));
            assert_eq!(number(&wav[40..44]) as usize, 5 * width);
        }
    }

    #[test]
    fn samples_are_rounded_to_the_nearest_value() {
        let samples = [0.0, 1.0, -1.0, 0.5, -0.5, 1.6 / 32767.0, -1.6 / 32767.0, 3.0, -3.0];
        let wav = file(16, &samples);
        let values: Vec<_> = wav[44..].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
        assert_eq!(values, [0, 32767, -32767, 16384, -16384, 2, -2, 32767, -32767]);

        let wav = file(24, &samples[..5]);
        let values: Vec<_> =
            wav[44..].chunks(3).map(|b| i32::from_le_bytes([b[0], b[1], b[2], 0]) << 8 >> 8).collect();
        assert_eq!(values, [0, 8388607, -8388607, 4194304, -4194304]);
    }
}
