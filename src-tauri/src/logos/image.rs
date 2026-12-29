use super::Finder;
use crate::config::check_image_url;
use reqwest::{Error, Response};

const MAX_IMAGE: usize = 8 << 20;

fn describe_failure(_error: Error) -> String
{
    "Could not load this image.".into()
}

async fn read_image(mut answer: Response) -> Result<Vec<u8>, String>
{
    let mut bytes = Vec::new();

    while let Some(chunk) = answer.chunk().await.map_err(describe_failure)? {
        bytes.extend_from_slice(&chunk);
        if bytes.len() > MAX_IMAGE {
            return Err("This image is too large.".into());
        }
    }
    Ok(bytes)
}

impl Finder {
    /// A page may display an image from another site, but not read its pixels.
    pub async fn load_image(&self, url: &str) -> Result<Vec<u8>, String>
    {
        check_image_url(url)?;
        let answer = self.http.get(url).send().await;
        let answer = answer.and_then(Response::error_for_status);
        read_image(answer.map_err(describe_failure)?).await
    }
}
