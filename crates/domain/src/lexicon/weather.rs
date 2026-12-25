//! What the weather is called, and what to do about it (#608).

use crate::weather::WeatherKind;

pub(super) fn name(kind: WeatherKind) -> [&'static str; 2] {
    match kind {
        WeatherKind::Thunderstorm => ["A thunderstorm breaks", "Gök gürlüyor"],
        WeatherKind::Blizzard => ["A blizzard sweeps in", "Tipi bastırıyor"],
        WeatherKind::Sandstorm => ["A sandstorm rises", "Kum fırtınası kopuyor"],
        WeatherKind::Mist => ["Mist creeps in", "Sis çöküyor"],
        WeatherKind::EmberRain => ["It rains embers", "Kor yağıyor"],
    }
}

pub(super) fn hint(kind: WeatherKind) -> [&'static str; 2] {
    match kind {
        WeatherKind::Thunderstorm => ["Lure foes onto the marks", "Düşmanları işaretlere çek"],
        WeatherKind::Blizzard => ["The cold slows all but those by the fire", "Ateşin başındakiler üşümez"],
        WeatherKind::Sandstorm => ["The wind pushes everyone", "Rüzgâr herkesi sürüklüyor"],
        WeatherKind::Mist => ["Foes far off lose their way", "Uzaktaki düşmanlar yolunu şaşırıyor"],
        WeatherKind::EmberRain => ["Stay off the marks", "İşaretlerden uzak dur"],
    }
}
