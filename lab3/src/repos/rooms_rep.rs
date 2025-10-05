use crate::{models::{decorators::{MetadataEntity, Table}, entity::{Entity, MakeFieldsMetadata}}, schema::{context::DbContext, rooms::Rooms}};
use std::sync::{Arc};
pub struct RoomsRep {
    context: Arc<DbContext>
}
impl RoomsRep {
    pub fn new(context: Arc<DbContext>) -> Self {
        RoomsRep { context }
    }
    pub fn select_all(&self) -> Vec<Rooms> {
        let room_proto = Entity {
            table: Table::new("Rooms").schema("Essence"),
            data: None 
        };
        let sql_req : String = self.context.rooms.generate_select_sql(&room_proto);
        let rows = self.context.client.lock().unwrap().query(&sql_req, &[]).unwrap();
        let meta = room_proto.columns();
        let column_names: Vec<&str> = meta.iter().map(|col| col.name.as_str()).collect();
        let mut result : Vec<Rooms> = Vec::new();
        for row in rows {
            let id : i64 = row.get(column_names[0]);
            let number : f64 = row.get(column_names[1]);
            let room_type : String = row.get(column_names[2]);
            let cost_per_night : f64 = row.get(column_names[3]);
            let capacity: f64 = row.get(column_names[4]);
            result.push(Rooms { id, number, room_type, cost_per_night, capacity});
        }
        result
    }
    pub fn insert(&self, entities: &Entity<Rooms>) {
        let sql_req = self.context.rooms.generate_insert_sql(&entities);
        self.context.client.lock().unwrap().query(&sql_req, &[]);
    }
}
