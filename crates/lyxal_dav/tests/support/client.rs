// SPDX-License-Identifier: AGPL-3.0-only

//! Requêtes d'essai, exécutées sans tâche ni réseau : le magasin d'essai répond aussitôt.

use super::memory_store::{path, MemoryStore};
use lyxal_dav::webdav::{
    DavBody, DavContext, DavEngine, DavFailure, DavHeaders, DavLimits, DavMemory, DavMethod,
    DavRequestError, ResourcePath,
};
use std::{
    future::Future,
    pin::pin,
    sync::Arc,
    task::{Context, Poll, Waker},
};

pub const HOST: &str = "dav.example.test";
pub const PREFIX: &str = "https://dav.example.test/ns/sync/";
pub const ME: &str = "/dav/alpha/principals/jean/";

/// Exécute un futur qui n'attend rien.
pub fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("le magasin d'essai n'attend jamais"),
    }
}

/// Mémoire comptée : le plus haut demandé, sous un plafond.
pub struct Budget {
    pub limit: usize,
    pub held: usize,
}

impl Budget {
    pub fn unlimited() -> Self {
        Self {
            limit: usize::MAX,
            held: 0,
        }
    }
}

impl DavMemory for Budget {
    fn hold(&mut self, bytes: usize) -> bool {
        if bytes <= self.limit {
            self.held = self.held.max(bytes);
        }
        bytes <= self.limit
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    pub body: String,
}

impl Reply {
    pub fn header(&self, name: &str) -> Option<&str> {
        let mut found = self.headers.iter().filter(|(other, _)| *other == name);
        found.next().map(|(_, value)| value.as_str())
    }
}

/// Moteur sur `store`, pour jean.
pub fn engine(store: Arc<MemoryStore>) -> DavEngine {
    let context = DavContext {
        principal: path(ME),
        principals: path("/dav/alpha/principals/"),
        authority: HOST.to_string(),
        sync_prefix: PREFIX.to_string(),
    };
    DavEngine::new(store, context)
}

/// Requête entière ; une requête illisible rend `400` sans passer par le moteur, comme l'hôte.
pub fn send(
    store: &Arc<MemoryStore>,
    method: &str,
    address: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> Reply {
    try_send(
        store,
        method,
        address,
        headers,
        body,
        &mut Budget::unlimited(),
    )
    .unwrap()
}

pub fn try_send(
    store: &Arc<MemoryStore>,
    method: &str,
    address: &str,
    headers: &[(&str, &str)],
    body: &str,
    budget: &mut Budget,
) -> Result<Reply, DavFailure> {
    let refused = |status| {
        Ok(Reply {
            status,
            headers: Vec::new(),
            body: String::new(),
        })
    };
    let read = headers
        .iter()
        .map(|(name, value)| (*name, value.as_bytes()));
    let Ok(headers) = DavHeaders::read(read, HOST) else {
        return refused(400);
    };
    let limits = DavLimits::default();
    let method = DavMethod::parse(method);
    let call = match method.read(&headers, body.as_bytes().to_vec(), &limits) {
        Ok(call) => call,
        Err(DavRequestError::MediaType) => return refused(415),
        Err(_) => return refused(400),
    };
    let Ok(address) = ResourcePath::parse(address) else {
        return refused(404);
    };
    let reply = now(engine(store.clone()).answer(&address, &headers, call, budget))?;
    let body = match reply.body {
        DavBody::Empty | DavBody::Length(_) => String::new(),
        DavBody::Document(text) => text,
        DavBody::Content(bytes) => String::from_utf8(bytes).unwrap(),
        DavBody::Listing(mut listing) => {
            let mut all = String::new();
            while let Some(chunk) = now(listing.next(budget))? {
                all.push_str(&chunk);
            }
            all
        }
    };
    Ok(Reply {
        status: reply.status,
        headers: reply.headers,
        body,
    })
}
