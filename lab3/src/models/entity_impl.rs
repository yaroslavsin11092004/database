use crate::models::decorators::{MetadataEntity, Table};
use crate::models::entity::{Entity, EntityManager, EntityValues};
impl<T> Entity<T> {
    pub fn new(data_val: T, table_val: Table) -> Self {
        Entity {
            data: Some(data_val),
            table: table_val
        }
    }
}
impl<T: EntityValues> EntityValues for Entity<T> {
    fn get_sql_values(&self) -> Vec<String> {
        match &self.data {
            Some(data) => data.get_sql_values(),
            None => vec![]
        }
    }
}
impl<T> EntityManager<T>
where T: MetadataEntity{
    pub fn new()->Self {
        EntityManager {
            _marker: std::marker::PhantomData
        }
    }
    pub fn generate_select_sql(&self, entity: &T)->String {
        format!("SELECT * FROM \"{}\".\"{}\"",entity.schema_name().unwrap(), entity.table_name())
    }
    pub fn generate_insert_sql(&self, entity: &T) -> String 
    where T: EntityValues + MetadataEntity {
        let mut columns : Vec<String> = entity.columns().iter().map(|col| format!("\"{}\"", col.name.clone())).collect();
        columns.remove(0);
        let mut values = entity.get_sql_values();
        values.remove(0);
        format!("INSERT INTO \"{}\".\"{}\" ({}) VALUES ({})",entity.schema_name().unwrap(), entity.table_name(), columns.join(", "), values.join(", "))
    }
}
