use actix_web::{get, web, Error, HttpRequest, HttpResponse};
use actix_ws::Message;
use futures_util::StreamExt;
use serde::Deserialize;

use crate::auth::verify_token;
use crate::routes::AppState;

#[derive(Deserialize)]
pub struct WsQuery {
    pub token: String,
}

#[get("/ws")]
pub async fn vehicle_ws(
    req: HttpRequest,
    query: web::Query<WsQuery>,
    stream: web::Payload,
    state: web::Data<AppState>,
) -> Result<HttpResponse, Error> {
    if let Err(err_msg) = verify_token(&query.token) {
        return Ok(HttpResponse::Unauthorized().body(err_msg));
    }

    let (res, mut session, mut msg_stream) = actix_ws::handle(&req, stream)?;
    let mut rx = state.tx.subscribe();

    actix_web::rt::spawn(async move {
        loop {
            tokio::select! {
                Ok(vehicles_json) = rx.recv() => {
                    if session.text(vehicles_json).await.is_err() {
                        break;
                    }
                }
                Some(Ok(msg)) = msg_stream.next() => {
                    match msg {
                        Message::Ping(bytes) => {
                            let _ = session.pong(&bytes).await;
                        }
                        Message::Close(_) => break,
                        _ => {}
                    }
                }
                else => break,
            }
        }
        let _ = session.close(None).await;
    });

    Ok(res)
}
