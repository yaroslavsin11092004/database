use std::sync::Mutex;

use crate::Rooms;
use crate::models::entity::{EntityManager,Entity};
use postgres::{NoTls, Client};
pub struct DbContext {
    pub client: Mutex<Client>,
    pub rooms: EntityManager<Entity<Rooms>>
}
impl DbContext {
    pub fn new(conn_str : &str) -> Self {
        DbContext {
            client: Mutex::new(Client::connect(conn_str,NoTls).unwrap()),
            rooms: EntityManager::new()
        }
    }
}
