use std::{
    collections::HashMap,
    sync::{Arc, Mutex, RwLock},
};

use async_lsp::lsp_types::Url;
use ropey::Rope;
use voxalfa_core::{output::FinalOutput, validation::Validator};

#[derive(Debug)]
pub struct Document {
    pub uri: Url,
    pub version: i32,
    pub source: String,
    pub data: FinalOutput,
    pub rope: Rope,
}

impl Document {
    pub fn new(uri: Url, version: i32, source: String, data: FinalOutput) -> Self {
        Self {
            rope: Rope::from_str(&source),
            uri,
            version,
            source,
            data,
        }
    }
}

pub struct DocumentStore {
    documents: RwLock<HashMap<Url, Arc<Document>>>,
    validator: Mutex<Validator>,
}

impl DocumentStore {
    pub fn new(validator: Validator) -> Self {
        Self {
            documents: RwLock::new(HashMap::new()),
            validator: Mutex::new(validator),
        }
    }

    pub fn open(&self, uri: Url, version: i32, source: String) -> Arc<Document> {
        let document = self.analyze(uri.clone(), version, source);

        self.documents
            .write()
            .unwrap()
            .insert(uri, Arc::clone(&document));

        document
    }

    pub fn update(&self, uri: &Url, version: i32, source: String) -> Option<Arc<Document>> {
        let exists = self.documents.read().unwrap().contains_key(uri);

        if !exists {
            return None;
        }

        let document = self.analyze(uri.clone(), version, source);

        self.documents
            .write()
            .unwrap()
            .insert(uri.clone(), Arc::clone(&document));

        Some(document)
    }

    pub fn get(&self, uri: &Url) -> Option<Arc<Document>> {
        self.documents.read().unwrap().get(uri).cloned()
    }

    pub fn get_versioned(&self, uri: &str, version: i32) -> Option<Arc<Document>> {
        let uri = uri.parse::<Url>().ok()?;

        self.get(&uri).filter(|doc| doc.version == version)
    }

    pub fn remove(&self, uri: &Url) -> Option<Arc<Document>> {
        self.documents.write().unwrap().remove(uri)
    }

    pub fn clear(&self) {
        self.documents.write().unwrap().clear();
    }

    fn analyze(&self, uri: Url, version: i32, source: String) -> Arc<Document> {
        let data = self.validator.lock().unwrap().analyze(&source);

        Arc::new(Document::new(uri, version, source, data))
    }
}
