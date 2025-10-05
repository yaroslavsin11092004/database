use crate::models::decorators::{MetadataEntity, Table};
use crate::models::entity::{Entity, MakeFieldsMetadata};
impl Table {
    pub fn new(name: &str) -> Self{
        Table{
            name: name.to_string(),
            schema: None
        }
    }
    pub fn schema(mut self, value: &str) -> Self {
        self.schema = Some(value.to_string());
        self
    }
}
impl<T> MetadataEntity for Entity<T>
where T: MakeFieldsMetadata,{
    fn table_name(&self) -> String {
       self.table.name.clone() 
    }
    fn schema_name(&self) -> Option<String> {
        self.table.schema.clone()
    }
    fn columns(&self) -> Vec<super::decorators::MetadataColumn> {
        T::make_fields_metadata()
    }
    fn primary_keys(&self) -> Vec<String> {
        T::make_fields_metadata().into_iter().filter(|col| col.is_key).map(|col|col.name).collect()
    }
}
