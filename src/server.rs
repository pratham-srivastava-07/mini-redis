// implementing grpc server code here

use std::{collections::HashMap, sync::{Arc, Mutex}};
use tonic::{Request, Response, Status};
use kvstore::key_value_server::{KeyValue, KeyValueServer};
use kvstore::{SetRequest, SetResponse, GetRequest, GetResponse, DeleteRequest, DeleteResponse};

pub mod kvstore {
    tonic::include_proto!("kvstore");
}

#[derive(Debug, Default)]
pub struct KvStore {
    store: Arc<Mutex<HashMap<String, String>>>,
}


#[tonic::async_trait]
impl KeyValue for KvStore {
    async fn set(&self, request: Request<SetRequest>) -> Result<Response<SetResponse>, Status> {
        let req = request.into_inner();
        let mut map = self.store.lock().unwrap();
        map.insert(req.key, req.value);

        Ok(Response::new(SetResponse { success: true, message: "Successfully stored key value pair".into() }))
    }

    async fn get(&self, request: Request<GetRequest>) -> Result<Response<GetResponse>, Status> {
        let req = request.into_inner();
        let map = self.store.lock().unwrap();
        if let Some(value) = map.get(&req.key) {
            Ok(Response::new(GetResponse { found: true, value: value.to_string(), message: "got value".into()}))
        } else {
            Ok(Response::new(GetResponse { found: false, value: "No value found".into(), message: "None".into() }))
        }
    }

    async fn delete(&self, request: Request<DeleteRequest>) -> Result<Response<DeleteResponse>, Status> {
        let req = request.into_inner();
        let mut map = self.store.lock().unwrap();

        map.remove(&req.key);

        Ok(Response::new(DeleteResponse { success:true, message: "Key deleted successfully".into() }))
    }
}

pub async fn start_server() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;
    let kv_store = KvStore::default();

    println!("gRPC Server running on {}", addr);

    tonic::transport::Server::builder()
        .add_service(KeyValueServer::new(kv_store))
        .serve(addr)
        .await?;

    Ok(())
}