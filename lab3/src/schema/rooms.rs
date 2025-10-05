use crate::models::{decorators::{MetadataColumn}, entity::{MakeFieldsMetadata,EntityValues}};
use orm_derive::{EntityValues, MakeFieldsMetadata};

#[derive(Debug, MakeFieldsMetadata, EntityValues)]
pub struct Rooms {
    #[column(name = "id", primary_key)]
    pub id: i64,
    #[column(name = "Number")]
    pub number: f64,
    #[column(name = "Type")]
    pub room_type: String,
    #[column(name = "CostPerNight")]
    pub cost_per_night: f64,
    #[column(name = "Capacity")]
    pub capacity: f64
}
impl Rooms {
    pub fn new() -> Self {
        Rooms { id: 0, number: 0.0, room_type: String::from(""), cost_per_night: 0.0, capacity: 0.0 }
    }
}
