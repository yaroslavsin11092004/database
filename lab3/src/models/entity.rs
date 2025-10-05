use crate::models::decorators::{MetadataColumn, MetadataEntity, Table};
#[derive(Debug)]
pub struct Entity<T> {
    pub table: Table,
    pub data: Option<T>
}
pub trait MakeFieldsMetadata {
    fn make_fields_metadata() -> Vec<MetadataColumn>;
}
pub trait EntityValues {
    fn get_sql_values(&self) -> Vec<String>;
}
pub struct EntityManager<T>
where T:MetadataEntity,{
    pub _marker: std::marker::PhantomData<T>
}
