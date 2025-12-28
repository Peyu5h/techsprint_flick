use flik_server::{get_flick_collection, get_mongo_client, FlickObject};
use http::StatusCode;
use http_body_util::BodyExt;
use serde_json::json;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    if req.method() == "OPTIONS" {
        return Ok(Response::builder()
            .status(StatusCode::OK)
            .header("Access-Control-Allow-Origin", "*")
            .header("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
            .header("Access-Control-Allow-Headers", "Content-Type")
            .body("".into())?);
    }

    if req.method() != "POST" {
        return Ok(Response::builder()
            .status(StatusCode::METHOD_NOT_ALLOWED)
            .header("Access-Control-Allow-Origin", "*")
            .body("".into())?);
    }

    let body_bytes = req
        .into_body()
        .collect()
        .await
        .map_err(|e| Error::from(format!("Failed to read body: {}", e)))?
        .to_bytes();

    let flick_json: FlickObject = match serde_json::from_slice(&body_bytes) {
        Ok(f) => f,
        Err(e) => {
            return Ok(Response::builder()
                .status(StatusCode::BAD_REQUEST)
                .header("Access-Control-Allow-Origin", "*")
                .header("Content-Type", "application/json")
                .body(
                    json!({"error": format!("Invalid JSON: {}", e)})
                        .to_string()
                        .into(),
                )?);
        }
    };
    let client = match get_mongo_client().await {
        Ok(c) => c,
        Err(e) => {
            return Ok(Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .header("Access-Control-Allow-Origin", "*")
                .header("Content-Type", "application/json")
                .body(json!({"error": e.to_string()}).to_string().into())?);
        }
    };

    let collection = get_flick_collection(client);
    let created_flick = flick_json.with_id().with_creation_time();

    match collection.insert_one(&created_flick).await {
        Ok(_) => Ok(Response::builder()
            .status(StatusCode::OK)
            .header("Access-Control-Allow-Origin", "*")
            .header("Content-Type", "application/json")
            .body(
                json!({
                    "status": "success",
                    "data": {
                        "message": "flick created successfully",
                        "_id": &created_flick._id
                    }
                })
                .to_string()
                .into(),
            )?),
        Err(err) => Ok(Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .header("Access-Control-Allow-Origin", "*")
            .header("Content-Type", "application/json")
            .body(
                json!({
                    "status": "error",
                    "error": {
                        "message": "failed to create flick",
                        "details": err.to_string()
                    }
                })
                .to_string()
                .into(),
            )?),
    }
}
