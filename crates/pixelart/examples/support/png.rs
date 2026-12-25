//! Writes a picture as a PNG, for the examples that draw some.

pub type Rgb = [u8; 3];

/// A PNG, `size` wide and high. Big flat pixels, so runs are all the packing it needs.
pub fn png(size: (usize, usize), color: impl Fn(usize, usize) -> Rgb) -> Vec<u8> {
    let (width, height) = size;
    let mut raw = Vec::new();
    let mut above = vec![0; width * 3];
    for y in 0..height {
        // Each row as what changed from the one above (PNG's filter 2):
        // mostly nothing.
        let row: Vec<u8> = (0..width).flat_map(|x| color(x, y)).collect();
        raw.push(2);
        raw.extend(row.iter().zip(&above).map(|(now, before)| now.wrapping_sub(*before)));
        above = row;
    }
    let [width, height] = [width, height].map(|side| (side as u32).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    // Eight bits a channel, RGB.
    chunk(&mut out, b"IHDR", &[&width[..], &height, &[8, 2, 0, 0, 0]].concat());
    chunk(&mut out, b"IDAT", &zlib(&raw));
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    let body = [&kind[..], data].concat();
    out.extend(&body);
    let mut crc = u32::MAX;
    for byte in body {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
        }
    }
    out.extend((!crc).to_be_bytes());
}

/// Deflate with its fixed codes and one kind of match: the pixel before, over
/// and over.
fn zlib(raw: &[u8]) -> Vec<u8> {
    let mut bits = Bits { out: vec![0x78, 0x01], held: 0, count: 0 };
    bits.low_first(0b011, 3);
    let mut at = 0;
    while at < raw.len() {
        let run = (at..raw.len().min(at + 258)).take_while(|&i| i >= 3 && raw[i] == raw[i - 3]).count();
        if run == 258 {
            bits.high_first(0b1100_0101, 8);
            bits.high_first(2, 5);
            at += 258;
        } else if run >= 3 {
            // Length 3, distance 3.
            bits.high_first(1, 7);
            bits.high_first(2, 5);
            at += 3;
        } else {
            match u32::from(raw[at]) {
                byte @ 0..144 => bits.high_first(0x30 + byte, 8),
                byte => bits.high_first(0x190 + byte - 144, 9),
            }
            at += 1;
        }
    }
    bits.high_first(0, 7);
    bits.low_first(0, 7);
    let (a, b) = raw.iter().fold((1u32, 0u32), |(a, b), &byte| {
        let a = (a + u32::from(byte)) % 65521;
        (a, (b + a) % 65521)
    });
    bits.out.extend((b << 16 | a).to_be_bytes());
    bits.out
}

struct Bits {
    out: Vec<u8>,
    held: u32,
    count: u32,
}

impl Bits {
    fn low_first(&mut self, value: u32, count: u32) {
        for bit in 0..count {
            self.held |= (value >> bit & 1) << self.count;
            self.count += 1;
            if self.count == 8 {
                self.out.push(self.held as u8);
                (self.held, self.count) = (0, 0);
            }
        }
    }

    /// Deflate's codes go in from their highest bit.
    fn high_first(&mut self, code: u32, count: u32) {
        for bit in (0..count).rev() {
            self.low_first(code >> bit & 1, 1);
        }
    }
}
