#[derive(Debug,Clone)]
pub struct Table {
    pub name: String,
    pub schema: Option<String>
}
#[derive(Debug,Clone)]
pub struct MetadataColumn {
    pub name: String,
    pub is_key: bool,
    pub is_required: bool
}
pub trait MetadataEntity {
    fn table_name(&self) -> String;
    fn schema_name(&self) -> Option<String>;
    fn columns(&self) -> Vec<MetadataColumn>;
    fn primary_keys(&self) -> Vec<String>;
}
