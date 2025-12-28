use flik_server::{get_flick_collection, get_mongo_client};
use http::StatusCode;
use mongodb::bson::doc;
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

    let path = req.uri().path();
    let id = path.split('/').last().unwrap_or("");

    if id.is_empty() {
        return Ok(Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .header("Access-Control-Allow-Origin", "*")
            .header("Content-Type", "application/json")
            .body(json!({"error": "ID is required"}).to_string().into())?);
    }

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

    match collection.find_one(doc! { "_id": id }).await {
        Ok(Some(mut flick_obj)) => {
            let mut detected_data = Vec::new();

            let api_key = std::env::var("GEMINI_API_KEY").unwrap_or_default();

            for flick in &mut flick_obj.flicks {
                let lang = if flick.language.as_deref() == Some("Autodetect")
                    && !api_key.is_empty()
                    && !flick.content.is_empty()
                {
                    match call_gemini(&flick.content, &api_key).await {
                        Ok(gemini_resp) => gemini_resp,
                        Err(e) => format!("Unknown (AI Error: {})", e),
                    }
                } else if flick.language.as_deref() == Some("Autodetect") {
                    "Unknown (No Key)".to_string()
                } else {
                    flick.language.clone().unwrap_or("Unknown".to_string())
                };
                detected_data.push(lang);
            }

            Ok(Response::builder()
                .status(StatusCode::OK)
                .header("Access-Control-Allow-Origin", "*")
                .header("Content-Type", "application/json")
                .body(json!({"languages": detected_data}).to_string().into())?)
        }
        Ok(None) => Ok(Response::builder()
            .status(StatusCode::NOT_FOUND)
            .header("Access-Control-Allow-Origin", "*")
            .header("Content-Type", "application/json")
            .body(
                json!({"error": format!("no flick found with _id: {}", id)})
                    .to_string()
                    .into(),
            )?),
        Err(err) => Ok(Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .header("Access-Control-Allow-Origin", "*")
            .header("Content-Type", "application/json")
            .body(json!({"error": err.to_string()}).to_string().into())?),
    }
}

async fn call_gemini(code: &str, api_key: &str) -> Result<String, Error> {
    let client = reqwest::Client::new();
    let prompt = format!(
        "Identify the programming language of this code. Return ONLY the language name. Code: {}",
        code.chars().take(1000).collect::<String>()
    );

    let res = client.post(format!(
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-pro:generateContent?key={}",
            api_key
        ))
        .json(&json!({
            "contents": [{
                "parts": [{"text": prompt}]
            }]
        }))
        .send()
        .await?;

    let json_res: serde_json::Value = res.json().await?;

    if let Some(text) = json_res["candidates"][0]["content"]["parts"][0]["text"].as_str() {
        Ok(text.trim().to_string())
    } else {
        Ok("Unknown".to_string())
    }
}
