use std::collections::HashMap;
use std::env;

use tonic::{transport::Server, Request, Response, Status};

use envoy_types::ext_authz::v3::pb::{
    Address, Authorization, AuthorizationServer, CheckRequest, CheckResponse, DeniedHttpResponse,
    HeaderAppendAction, HeaderValue, HeaderValueOption, HttpResponse, HttpStatus, HttpStatusCode,
    OkHttpResponse, QueryParameter,
};
use envoy_types::pb::google::rpc;

struct DemoAuthorization;

#[tonic::async_trait]
impl Authorization for DemoAuthorization {
    async fn check(
        &self,
        request: Request<CheckRequest>,
    ) -> Result<Response<CheckResponse>, Status> {
        let request = request.get_ref();
        let headers = get_client_headers(request)
            .ok_or_else(|| Status::invalid_argument("missing HTTP request attributes"))?;

        // The source IP reported by Envoy, without the port.
        let client_address = get_client_address(request).unwrap_or("-");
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

fn get_client_headers(request: &CheckRequest) -> Option<&HashMap<String, String>> {
    let request = request.attributes.as_ref()?.request.as_ref()?;
    Some(&request.http.as_ref()?.headers)
}

fn get_client_address(request: &CheckRequest) -> Option<&str> {
    let source = request.attributes.as_ref()?.source.as_ref()?;
    let Address::SocketAddress(socket) = source.address.as_ref()?.address.as_ref()? else {
        return None;
    };
    Some(&socket.address)
}

fn allowed(client_id: &str) -> CheckResponse {
    let mut query = QueryParameter::default();
    query.key = "auth_source".into();
    query.value = "ext_authz".into();

    let mut upstream = OkHttpResponse::default();
    upstream.headers_to_remove.push("authorization".into());
    upstream.headers.push(header(
        "x-client-id",
        client_id,
        HeaderAppendAction::OverwriteIfExistsOrAdd,
    ));
    upstream.query_parameters_to_set.push(query);

    check_response(
        rpc::Code::Ok,
        "request is valid",
        HttpResponse::OkResponse(upstream),
    )
}

fn denied(reason: &str) -> CheckResponse {
    let mut http_status = HttpStatus::default();
    http_status.set_code(HttpStatusCode::Unauthorized);

    let mut downstream = DeniedHttpResponse::default();
    downstream.status = Some(http_status);
    downstream.headers.push(header(
        "www-authenticate",
        "Bearer",
        HeaderAppendAction::AppendIfExistsOrAdd,
    ));
    downstream.body = "Unauthorized".into();

    check_response(
        rpc::Code::Unauthenticated,
        reason,
        HttpResponse::DeniedResponse(downstream),
    )
}

fn header(key: &str, value: &str, action: HeaderAppendAction) -> HeaderValueOption {
    let mut header = HeaderValue::default();
    header.key = key.into();
    header.value = value.into(); // Leave `raw_value` unset.

    let mut option = HeaderValueOption::default();
    option.header = Some(header);
    option.set_append_action(action);
    option
}

fn check_response(code: rpc::Code, message: &str, http_response: HttpResponse) -> CheckResponse {
    let mut status = rpc::Status::default();
    status.code = code.into();
    status.message = message.into();

    let mut response = CheckResponse::default();
    response.status = Some(status);
    response.http_response = Some(http_response);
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
