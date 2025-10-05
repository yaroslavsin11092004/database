mod models;
mod schema;
mod repos;
use models::{entity::{Entity}, decorators::Table};
use schema::{rooms::Rooms,context::DbContext};
use std::{error, sync::Arc};
use repos::rooms_rep::RoomsRep;
fn print_room(val: &Vec<Rooms>) {
    for room in val {
        println!("{} - {} - {} - {} - {}",room.id, room.number, room.room_type, room.cost_per_night, room.capacity);
    }
}

fn main() -> Result<(),Box<dyn error::Error>>{

    let conn_str = String::from("host=localhost port=5432 user=postgres dbname=LabWorkDB");
    let db_context : Arc<DbContext> = Arc::new(DbContext::new(&conn_str));
    let rep = RoomsRep::new(db_context);
    let test = Entity {
        table: Table::new("Rooms").schema("Essence"),
        data: Some(Rooms {
            id: 20,
            number: 92.0,
            room_type: "стандартная".to_string(),
            cost_per_night: 234.0,
            capacity: 2.0 
        })
    };
    rep.insert(&test);
    let r = rep.select_all();
    print_room(&r);
    return Ok(());
}
