use std::sync::Arc;

use async_lsp::{
    ClientSocket, LanguageClient,
    lsp_types::{PublishDiagnosticsParams, Url},
    router::Router,
};

use voxalfa_core::validation::Validator;

use crate::{diagnostics::convert_diagnostic, state::DocumentStore};

pub struct ServerState {
    pub client: ClientSocket,
    pub documents: Arc<DocumentStore>,
}

impl ServerState {
    pub fn new_router(client: ClientSocket, validator: Validator) -> Router<Self> {
        Self::with_documents(client, Arc::new(DocumentStore::new(validator)))
    }

    pub fn with_documents(client: ClientSocket, documents: Arc<DocumentStore>) -> Router<Self> {
        Router::from_language_server(ServerState { client, documents })
    }

    pub fn publish_diagnostics(&mut self, uri: Url) {
        let Some(doc) = self.documents.get(&uri) else {
            return;
        };

        let diagnostics = doc
            .data
            .diagnostics
            .iter()
            .flat_map(|d| convert_diagnostic(&doc, d))
            .collect();

        let params = PublishDiagnosticsParams {
            uri,
            diagnostics,
            version: None,
        };

        if let Err(err) = self.client.publish_diagnostics(params) {
            tracing::error!("{err}")
        }
    }
}
