use std::env;
use tonic::{transport::Server, Request, Response, Status};

use envoy_types::ext_authz::v3::pb::{
    Authorization, AuthorizationServer, CheckRequest, CheckResponse,
};
use envoy_types::ext_authz::v3::{CheckRequestExt, CheckResponseExt};

struct DemoAuthorization;

#[tonic::async_trait]
impl Authorization for DemoAuthorization {
    async fn check(
        &self,
        request: Request<CheckRequest>,
    ) -> Result<Response<CheckResponse>, Status> {
        let headers = request
            .get_ref()
            .get_client_headers()
            .ok_or_else(|| Status::invalid_argument("missing HTTP request attributes"))?;

        // A fixed bearer token stands in for credential verification in this example.
        let status = match headers.get("authorization").map(String::as_str) {
            Some("Bearer valid-token") => Status::ok("request is valid"),
            Some(_) => Status::unauthenticated("invalid bearer token"),
            None => Status::unauthenticated("missing authorization header"),
        };

        // Both allow and deny are successful Check RPCs.
        Ok(Response::new(CheckResponse::with_status(status)))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server_port = env::var("SERVER_PORT").unwrap_or_else(|_| "50051".into());
    let addr = format!("0.0.0.0:{server_port}").parse()?;

    println!("AuthorizationServer listening on {addr}");

    Server::builder()
        .add_service(AuthorizationServer::new(DemoAuthorization))
        .serve(addr)
        .await?;

    Ok(())
}
