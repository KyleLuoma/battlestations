use std::{
    fs,
    io::{Read, Write},
    path::{Component, Path},
    time::Duration,
};

use anyhow::{Context, Result, ensure};
use reqwest::{Url, blocking::Client, redirect::Policy};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::{Mapping, Value};

use crate::{config, domain::Song};

const MAX_SOURCE_BYTES: u64 = 512 * 1024;
const MAX_RESPONSE_BYTES: u64 = 2 * 1024 * 1024;

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelConfig {
    base_url: String,
    api_key: String,
    model: String,
}

#[derive(Serialize)]
struct Request<'a> {
    model: &'a str,
    messages: Vec<Message<'a>>,
}

#[derive(Serialize)]
struct Message<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Deserialize)]
struct Response {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: ResponseMessage,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct ResponseMessage {
    content: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Draft {
    pub yaml: String,
    arrangement: String,
}

impl Draft {
    pub fn song(&self) -> Result<Song> {
        validate_draft(&self.yaml)?;
        serde_yaml_ng::from_str(&self.yaml).context("parsing validated draft")
    }
}

fn nonempty(value: &str, name: &str) -> Result<()> {
    ensure!(!value.trim().is_empty(), "{name} must not be empty");
    Ok(())
}

fn read_limited(path: &Path, limit: u64) -> Result<String> {
    let file = fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .with_context(|| format!("reading {}", path.display()))?;
    ensure!(
        bytes.len() as u64 <= limit,
        "{} is too large",
        path.display()
    );
    String::from_utf8(bytes).with_context(|| format!("{} is not UTF-8", path.display()))
}

fn completion_url(base: &str) -> Result<Url> {
    let mut url = Url::parse(base).context("invalid model base_url")?;
    ensure!(
        url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none(),
        "base_url must not contain credentials, a query, or a fragment"
    );
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    ensure!(
        url.scheme() == "https" || (url.scheme() == "http" && local),
        "base_url must use HTTPS (HTTP is allowed only for localhost)"
    );
    url.path_segments_mut()
        .map_err(|_| anyhow::anyhow!("base_url cannot contain path segments"))?
        .pop_if_empty()
        .extend(["chat", "completions"]);
    Ok(url)
}

fn load_system_prompt() -> Result<String> {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let prompt_path = Path::new(manifest_dir).join("prompts/song_generation.txt");
    read_limited(&prompt_path, 64 * 1024)
        .with_context(|| format!("loading system prompt from {}", prompt_path.display()))
}

pub fn load_model_config(config_path: &Path) -> Result<ModelConfig> {
    let config_text = read_limited(config_path, 64 * 1024)?;
    let config: ModelConfig = serde_yaml_ng::from_str(&config_text)
        .with_context(|| format!("parsing model config {}", config_path.display()))?;
    nonempty(&config.model, "model")?;
    nonempty(&config.api_key, "api_key")?;
    Ok(config)
}

pub fn generate(config_path: &Path, source_path: &Path, context: &str) -> Result<Draft> {
    let config = load_model_config(config_path)?;
    let source = read_limited(source_path, MAX_SOURCE_BYTES)?;
    generate_from_text(&config, &source, context)
}

pub fn generate_from_text(config: &ModelConfig, source: &str, context: &str) -> Result<Draft> {
    nonempty(context, "performance context")?;
    ensure!(
        source.len() as u64 <= MAX_SOURCE_BYTES,
        "song source is too large"
    );
    let url = completion_url(&config.base_url)?;
    nonempty(source, "song source")?;
    let system_prompt = load_system_prompt()?;
    let user_message = format!("Performance context:\n{context}\n\nSong source:\n{source}");
    let request = Request {
        model: &config.model,
        messages: vec![
            Message {
                role: "system",
                content: &system_prompt,
            },
            Message {
                role: "user",
                content: &user_message,
            },
        ],
    };
    let client = Client::builder()
        .timeout(Duration::from_secs(90))
        .redirect(Policy::none())
        .build()
        .context("creating model HTTP client")?;
    let response = client
        .post(url)
        .bearer_auth(&config.api_key)
        .json(&request)
        .send()
        .context("model request failed")?;
    ensure!(
        response.status().is_success(),
        "model service returned HTTP {}",
        response.status()
    );
    let mut bytes = Vec::new();
    response
        .take(MAX_RESPONSE_BYTES + 1)
        .read_to_end(&mut bytes)
        .context("reading model response")?;
    ensure!(
        bytes.len() as u64 <= MAX_RESPONSE_BYTES,
        "model response is too large"
    );
    let response: Response =
        serde_json::from_slice(&bytes).context("invalid model response JSON")?;
    let choice = response
        .choices
        .into_iter()
        .next()
        .context("model returned no choices")?;
    ensure!(
        choice.finish_reason.as_deref() == Some("stop"),
        "model response did not finish normally ({:?})",
        choice.finish_reason
    );
    let yaml = choice.message.content.context("model returned no text")?;
    validate_draft(&yaml)
}

pub fn validate_draft(yaml: &str) -> Result<Draft> {
    ensure!(
        !yaml
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t')),
        "model output contains unsupported control characters"
    );
    let song: Song =
        serde_yaml_ng::from_str(yaml).context("model output is not a valid song card")?;
    config::validate_song(&song).context("invalid generated song card")?;
    let safe_text = |text: &str| {
        !text
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
    };
    let safe_optional = |value: &Option<String>| value.as_deref().is_none_or(safe_text);
    let safe_section = |section: &crate::domain::Section| {
        section.text_values().into_iter().all(safe_text)
            && section.instruments().iter().all(|id| safe_text(id))
    };
    ensure!(
        safe_text(&song.id)
            && safe_text(&song.title)
            && safe_text(&song.artist)
            && song.arrangements.iter().all(|arrangement| {
                safe_text(&arrangement.id)
                    && safe_text(&arrangement.role)
                    && arrangement.instruments.iter().all(|instrument| {
                        safe_text(&instrument.id)
                            && safe_text(&instrument.name)
                            && safe_optional(&instrument.color)
                            && safe_optional(&instrument.midi_device)
                    })
                    && safe_optional(&arrangement.midi.device)
                    && safe_optional(&arrangement.midi.auto_patch)
                    && arrangement
                        .midi
                        .secondary_devices
                        .iter()
                        .all(|device| safe_text(device))
                    && arrangement.midi.instrument_patches.iter().all(|mapping| {
                        safe_text(&mapping.instrument_id)
                            && safe_text(&mapping.device)
                            && safe_text(&mapping.auto_patch)
                    })
                    && arrangement
                        .midi
                        .arpeggiator
                        .as_ref()
                        .is_none_or(|arpeggiator| safe_text(&arpeggiator.pattern))
                    && arrangement
                        .effects
                        .iter()
                        .all(|effect| safe_text(&effect.device))
                    && arrangement.unassigned_sections.iter().all(&safe_section)
                    && arrangement
                        .pages
                        .iter()
                        .all(|page| safe_text(&page.id) && page.sections.iter().all(&safe_section))
            }),
        "generated song contains unsupported control characters"
    );
    ensure!(
        song.arrangements.len() == 1,
        "generated song must have exactly one arrangement"
    );
    Ok(Draft {
        yaml: yaml.to_owned(),
        arrangement: song.arrangements[0].id.clone(),
    })
}

pub fn validate_filename(filename: &str) -> Result<()> {
    let mut components = Path::new(filename).components();
    ensure!(
        matches!(components.next(), Some(Component::Normal(_)))
            && components.next().is_none()
            && matches!(
                Path::new(filename).extension().and_then(|s| s.to_str()),
                Some("yaml" | "yml")
            ),
        "card filename must be a simple .yaml or .yml filename"
    );
    Ok(())
}

pub fn add_to_set(
    set_path: &Path,
    expected_set: &str,
    filename: &str,
    draft: &Draft,
) -> Result<crate::domain::Set> {
    validate_filename(filename)?;
    let metadata = fs::symlink_metadata(set_path).context("checking set file")?;
    ensure!(
        metadata.file_type().is_file(),
        "set must be a regular file, not a symlink"
    );
    ensure!(
        fs::read_to_string(set_path).context("reading set file")? == expected_set,
        "set changed during generation; restart and try again"
    );
    let mut set: Value = serde_yaml_ng::from_str(expected_set).context("parsing set file")?;
    let entries = set
        .get_mut("entries")
        .and_then(Value::as_sequence_mut)
        .context("set entries must be a list")?;
    let mut entry = Mapping::new();
    let song_reference = format!("songs/{filename}");
    entry.insert(Value::String("song".into()), Value::String(song_reference));
    entry.insert(
        Value::String("arrangement".into()),
        Value::String(draft.arrangement.clone()),
    );
    entries.push(Value::Mapping(entry));
    let serialized = serde_yaml_ng::to_string(&set).context("serializing set")?;
    let root = config::config_root_for_set(set_path);
    let songs_dir = root.join("songs");
    fs::create_dir_all(&songs_dir).context("creating songs directory")?;
    let card_path = songs_dir.join(filename);
    let parent = set_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut card = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&card_path)
        .with_context(|| format!("creating new card {}", card_path.display()))?;
    let save_result = (|| -> Result<crate::domain::Set> {
        card.write_all(draft.yaml.as_bytes())
            .context("writing card")?;
        card.sync_all().context("syncing card")?;
        let mut temp = tempfile::NamedTempFile::new_in(parent).context("creating temporary set")?;
        temp.as_file()
            .set_permissions(metadata.permissions())
            .context("setting set permissions")?;
        temp.write_all(serialized.as_bytes())
            .context("writing temporary set")?;
        temp.as_file().sync_all().context("syncing temporary set")?;
        let loaded = config::load_set(temp.path()).context("validating updated set")?;
        ensure!(
            fs::read_to_string(set_path).context("rechecking set file")? == expected_set,
            "set changed during save"
        );
        temp.persist(set_path).context("replacing set file")?;
        Ok(loaded)
    })();
    save_result.with_context(|| {
        format!(
            "card was created at {}; set may not have been updated",
            card_path.display()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::TcpListener, thread};

    fn example_draft() -> Draft {
        validate_draft(include_str!("../examples/practice-song.yaml")).unwrap()
    }

    #[test]
    fn requests_and_validates_card_using_local_openai_compatible_service() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = Vec::new();
            let mut chunk = [0; 4096];
            let header_end = loop {
                let count = stream.read(&mut chunk).unwrap();
                assert!(count > 0);
                request.extend_from_slice(&chunk[..count]);
                if let Some(index) = request.windows(4).position(|w| w == b"\r\n\r\n") {
                    break index + 4;
                }
            };
            let headers = String::from_utf8_lossy(&request[..header_end]);
            let length: usize = headers
                .lines()
                .find_map(|line| {
                    let (key, value) = line.split_once(':')?;
                    key.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse().unwrap())
                })
                .unwrap();
            while request.len() < header_end + length {
                let count = stream.read(&mut chunk).unwrap();
                assert!(count > 0);
                request.extend_from_slice(&chunk[..count]);
            }
            let body = serde_json::json!({
                "choices": [{"message": {"content": include_str!("../examples/practice-song.yaml")}, "finish_reason": "stop"}]
            }).to_string();
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body).unwrap();
            request
        });
        let dir = tempfile::tempdir().unwrap();
        let config_path = dir.path().join("model.json");
        fs::write(
            &config_path,
            format!(
                r#"{{"base_url":"http://{address}/v1","api_key":"test-key","model":"test-model"}}"#
            ),
        )
        .unwrap();
        let source = dir.path().join("source.txt");
        fs::write(&source, "Original practice cue: stop at the end.").unwrap();
        let draft = generate(&config_path, &source, "keys, focus on cues").unwrap();
        assert_eq!(draft.arrangement, "keys");
        let request = server.join().unwrap();
        let header_end = request.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
        let headers = String::from_utf8_lossy(&request[..header_end]).to_ascii_lowercase();
        assert!(headers.starts_with("post /v1/chat/completions "));
        assert!(headers.contains("authorization: bearer test-key"));
        let body: serde_json::Value = serde_json::from_slice(&request[header_end..]).unwrap();
        assert_eq!(body["model"], "test-model");
        let user = body["messages"][1]["content"].as_str().unwrap();
        assert!(user.contains("keys, focus on cues"));
        assert!(user.contains("Original practice cue"));
    }

    #[test]
    fn rejects_invalid_drafts_and_insecure_urls() {
        assert!(validate_draft("schema_version: 99").is_err());
        assert!(
            validate_draft(&format!(
                "{}\x1b",
                include_str!("../examples/practice-song.yaml")
            ))
            .is_err()
        );
        assert!(
            validate_draft(
                &include_str!("../examples/practice-song.yaml")
                    .replace("Practice Song", "Practice \\u001b Song")
                    .replace(
                        "title: Practice \\u001b Song",
                        "title: \"Practice \\u001b Song\""
                    )
            )
            .is_err()
        );
        assert!(completion_url("http://example.com/v1").is_err());
        assert!(completion_url("https://user:pass@example.com/v1").is_err());
        assert_eq!(
            completion_url("https://example.com/v1/").unwrap().as_str(),
            "https://example.com/v1/chat/completions"
        );
        let instrument_control = include_str!("../examples/when-you-were-young-multi.yaml")
            .replace("name: \"Guitar\"", "name: \"Guitar \\u001b\"");
        assert!(validate_draft(&instrument_control).is_err());
    }

    #[test]
    fn generation_prompt_examples_match_the_current_schema() {
        let prompt = include_str!("../prompts/song_generation.txt");
        let examples: Vec<_> = prompt
            .split("Output:\n---\n")
            .skip(1)
            .filter_map(|remaining| remaining.split("\n---").next())
            .collect();
        assert_eq!(examples.len(), 3);
        for example in examples {
            validate_draft(example).unwrap();
        }
    }

    #[test]
    fn saves_new_card_and_adds_it_without_overwriting_existing_data() {
        let dir = tempfile::tempdir().unwrap();
        let set_path = dir.path().join("set.yaml");
        fs::create_dir(dir.path().join("songs")).unwrap();
        fs::copy(
            concat!(env!("CARGO_MANIFEST_DIR"), "/examples/practice-song.yaml"),
            dir.path().join("songs/old.yaml"),
        )
        .unwrap();
        let original = "schema_version: 1\nid: test\ntitle: Test\nentries:\n  - song: songs/old.yaml\n    arrangement: keys\n";
        fs::write(&set_path, original).unwrap();
        let draft = example_draft();
        assert!(add_to_set(&set_path, original, "../outside.yaml", &draft).is_err());
        assert!(add_to_set(&set_path, original, "old.yaml", &draft).is_err());
        assert_eq!(fs::read_to_string(&set_path).unwrap(), original);
        fs::write(&set_path, format!("{original}# edited\n")).unwrap();
        assert!(add_to_set(&set_path, original, "new.yaml", &draft).is_err());
        assert!(!dir.path().join("songs/new.yaml").exists());
        fs::write(&set_path, original).unwrap();
        let updated = add_to_set(&set_path, original, "new.yaml", &draft).unwrap();
        assert_eq!(updated.entries.len(), 2);
        assert_eq!(config::load_set(&set_path).unwrap().entries.len(), 2);
        assert_eq!(
            fs::read_to_string(dir.path().join("songs/new.yaml")).unwrap(),
            draft.yaml
        );
    }
}
