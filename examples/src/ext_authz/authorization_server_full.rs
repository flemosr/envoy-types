use std::env;
use tonic::{transport::Server, Request, Response, Status};

use envoy_types::ext_authz::v3::pb::{
    Authorization, AuthorizationServer, CheckRequest, CheckResponse, HeaderAppendAction,
    HttpStatusCode,
};
use envoy_types::ext_authz::v3::{
    CheckRequestExt, CheckResponseExt, DeniedHttpResponseBuilder, OkHttpResponseBuilder,
};

struct DemoAuthorization;

#[tonic::async_trait]
impl Authorization for DemoAuthorization {
    async fn check(
        &self,
        request: Request<CheckRequest>,
    ) -> Result<Response<CheckResponse>, Status> {
        let request = request.get_ref();
        let headers = request
            .get_client_headers()
            .ok_or_else(|| Status::invalid_argument("missing HTTP request attributes"))?;

        // The source IP reported by Envoy, without the port.
        let client_address = request.get_client_address().map_or("-", String::as_str);
        // The requested URL path (e.g., /orders).
        let path = headers
            .get(":path")
            .and_then(|target| target.split('?').next()) // Omit the query string from the log.
            .unwrap_or("-");
        println!("check: client_address={client_address:?} path={path:?}");

        // A fixed bearer token stands in for credential verification in this example.
        let decision = match headers.get("authorization").map(String::as_str) {
            Some("Bearer valid-token") => allowed("demo-client"),
            Some(_) => denied("invalid bearer token"),
            None => denied("missing authorization header"),
        };

        // Both allow and deny are successful Check RPCs.
        Ok(Response::new(decision))
    }
}

fn allowed(client_id: &str) -> CheckResponse {
    let mut upstream = OkHttpResponseBuilder::new();
    upstream
        .remove_header("authorization")
        .add_header(
            "x-client-id",
            client_id,
            Some(HeaderAppendAction::OverwriteIfExistsOrAdd),
            false,
        )
        .set_query_parameter("auth_source", "ext_authz");

    let mut response = CheckResponse::with_status(Status::ok("request is valid"));
    response.set_http_response(upstream);
    response
}

fn denied(reason: &str) -> CheckResponse {
    let mut downstream = DeniedHttpResponseBuilder::new();
    downstream
        .set_http_status(HttpStatusCode::Unauthorized)
        .add_header("www-authenticate", "Bearer", None, false)
        .set_body("Unauthorized");

    let mut response = CheckResponse::with_status(Status::unauthenticated(reason));
    response.set_http_response(downstream);
    response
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
