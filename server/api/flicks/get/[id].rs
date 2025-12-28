use flik_server::{get_mongo_client, get_flick_collection, FlickObject};
use mongodb::bson::doc;
use serde_json::json;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};
use http::StatusCode;

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    // Handle CORS preflight
    if req.method() == "OPTIONS" {
        return Ok(Response::builder()
            .status(StatusCode::OK)
            .header("Access-Control-Allow-Origin", "*")
            .header("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
            .header("Access-Control-Allow-Headers", "Content-Type")
            .body("".into())?);
    }

    // Extract ID from path
    let path = req.uri().path();
    let id = path.split('/').last().unwrap_or("");
    
    if id.is_empty() {
        return Ok(Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .header("Access-Control-Allow-Origin", "*")
            .header("Content-Type", "application/json")
            .body(json!({"error": "ID is required"}).to_string().into())?);
    }

    // Get MongoDB client and collection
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

    // Query database
    match collection.find_one(doc! { "_id": id }).await {
        Ok(Some(flick)) => {
            let json_body = serde_json::to_string(&flick)
                .map_err(|e| Error::from(e.to_string()))?;
            
            Ok(Response::builder()
                .status(StatusCode::OK)
                .header("Access-Control-Allow-Origin", "*")
                .header("Content-Type", "application/json")
                .body(json_body.into())?)
        }
        Ok(None) => {
            Ok(Response::builder()
                .status(StatusCode::NOT_FOUND)
                .header("Access-Control-Allow-Origin", "*")
                .header("Content-Type", "application/json")
                .body(
                    json!({"error": format!("no flick found with _id: {}", id)}).to_string().into()
                )?)
        }
        Err(err) => {
            Ok(Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .header("Access-Control-Allow-Origin", "*")
                .header("Content-Type", "application/json")
                .body(json!({"error": err.to_string()}).to_string().into())?)
        }
    }
}
