use std::collections::HashMap;
use std::env;

use tonic::{transport::Server, Request, Response, Status};

use envoy_types::ext_authz::v3::pb::{
    Address, Authorization, AuthorizationServer, CheckRequest, CheckResponse, DeniedHttpResponse,
    HeaderAppendAction, HeaderValue, HeaderValueOption, HttpResponse, HttpStatus, HttpStatusCode,
    OkHttpResponse, QueryParameter,
};
use envoy_types::pb::google::rpc;

#[derive(Default)]
struct MyServer;

fn get_client_address(request: &CheckRequest) -> Option<&String> {
    let peer = request.attributes.as_ref()?.source.as_ref()?;
    let address = peer.address.as_ref()?.address.as_ref()?;
    if let Address::SocketAddress(socket_address) = address {
        return Some(&socket_address.address);
    }
    None
}

fn get_client_headers(request: &CheckRequest) -> Option<&HashMap<String, String>> {
    let request = request.attributes.as_ref()?.request.as_ref()?;
    Some(&request.http.as_ref()?.headers)
}

fn denied_response(status: Status) -> Result<Response<CheckResponse>, Status> {
    let mut http_status = HttpStatus::default();
    http_status.set_code(HttpStatusCode::Forbidden);

    let mut header = HeaderValue::default();
    header.key = "downstream-header".into();
    header.value = "downstream-header-value".into(); // Leave `raw_value` unset.

    let mut header_option = HeaderValueOption::default();
    header_option.header = Some(header);
    header_option.set_append_action(HeaderAppendAction::AppendIfExistsOrAdd);

    let mut denied_http_response = DeniedHttpResponse::default();
    denied_http_response.status = Some(http_status);
    denied_http_response.headers.push(header_option);
    denied_http_response.body = "FORBIDDEN".into();

    let mut rpc_status = rpc::Status::default();
    rpc_status.code = status.code().into();
    rpc_status.message = status.message().into();

    let mut denied_response = CheckResponse::default();
    denied_response.status = Some(rpc_status);
    denied_response.http_response = Some(HttpResponse::DeniedResponse(denied_http_response));

    Ok(Response::new(denied_response))
}

#[allow(unused)]
#[tonic::async_trait]
impl Authorization for MyServer {
    async fn check(
        &self,
        request: Request<CheckRequest>,
    ) -> Result<Response<CheckResponse>, Status> {
        println!("{request:?}");

        let request = request.into_inner();

        let client_address = get_client_address(&request)
            .ok_or_else(|| Status::invalid_argument("client address not provided by envoy"))?;

        // Validate `client_address`
        // ...
        // Possible to implement some basic rate-limiting

        let client_headers = get_client_headers(&request)
            .ok_or_else(|| Status::invalid_argument("client headers not populated by envoy"))?;

        let client_id = if let Some(authorization) = client_headers.get("authorization") {
            // Validate `authorization`
            // ...
            if authorization != "Bearer valid-token" {
                return denied_response(Status::unauthenticated(
                    "authorization token is not valid",
                ));
            }

            "client_id_value"
        } else {
            return denied_response(Status::unauthenticated(
                "authorization header not available",
            ));
        };

        let path = client_headers
            .get(":path")
            .ok_or_else(|| Status::invalid_argument(":path header not populated by envoy"))?;

        // Validate `path`
        // ...
        // Good place to check for cases of `Status::permission_denied`
        // since `client_id` could be known

        // Requests that reached this point are valid

        let mut header = HeaderValue::default();
        header.key = "extauthz-header".into();
        header.value = "extauthz-value".into(); // Leave `raw_value` unset.

        let mut header_option = HeaderValueOption::default();
        header_option.header = Some(header);
        header_option.set_append_action(HeaderAppendAction::AppendIfExistsOrAdd);

        let mut query_parameter = QueryParameter::default();
        query_parameter.key = "extauthz-query-param".into();
        query_parameter.value = "extauthz-query-value".into();

        let mut ok_http_response = OkHttpResponse::default();
        ok_http_response.headers.push(header_option);
        ok_http_response
            .query_parameters_to_set
            .push(query_parameter);

        let mut rpc_status = rpc::Status::default();
        rpc_status.code = rpc::Code::Ok.into();
        rpc_status.message = "request is valid".into();

        let mut ok_response = CheckResponse::default();
        ok_response.status = Some(rpc_status);
        ok_response.http_response = Some(HttpResponse::OkResponse(ok_http_response));

        Ok(Response::new(ok_response))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server_port = env::var("SERVER_PORT").unwrap_or("50051".into());
    let addr = format!("0.0.0.0:{server_port}").parse().unwrap();
    let server = MyServer;

    println!("AuthorizationServer listening on {addr}");

    Server::builder()
        .add_service(AuthorizationServer::new(server))
        .serve(addr)
        .await?;

    Ok(())
}
