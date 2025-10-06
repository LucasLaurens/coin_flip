use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub enum FlipEnum {
    Pile,
    Face,
}

impl From<i8> for FlipEnum {
    fn from(value: i8) -> Self {
        match value {
            0 => FlipEnum::Pile,
            1 => FlipEnum::Face,
            _ => panic!("Invalid value for FlipEnum: {value}"),
        }
    }
}

pub struct FlipStruct;

pub trait Flippable {
    fn flip() -> FlipEnum;
}

impl Flippable for FlipStruct {
    fn flip() -> FlipEnum {
        let mut rng = rand::rng();
        let coin: bool = rng.random();

        match coin {
            true => FlipEnum::Pile,
            false => FlipEnum::Face,
        }
    }
}

#[tauri::command]
pub fn flip() -> i8 {
    return match FlipStruct::flip() {
        FlipEnum::Pile => 0,
        FlipEnum::Face => 1
    }
}

