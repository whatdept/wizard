use crate::os::Platform;
use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::Deserialize;
use std::cmp::{Ordering, Reverse, max};
use std::time::Duration;

const DAILY_JSON_URL: &str = "https://builder.blender.org/download/daily/?format=json&v=2";
const REMOTE_TIMEOUT_SECS: u64 = 15;

#[derive(Debug, Deserialize, Clone)]
pub struct DailyBuild {
    pub url: String,
    pub version: String,
    pub risk_id: String,
    pub branch: String,
    pub hash: String,
    pub platform: String,
    pub architecture: String,
    pub file_name: String,
    pub file_mtime: u64,
    pub file_extension: String,
    #[serde(default)]
    pub checksum: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RemoteSection {
    pub stable: Vec<DailyBuild>,
    pub daily: Vec<DailyBuild>,
}

const LTS_VERSIONS: &[&str] = &["2.93", "3.3", "3.6", "4.2", "4.5", "5.2", "5.5"];

pub fn is_lts(version: &str) -> bool {
    LTS_VERSIONS
        .iter()
        .any(|&lts| version == lts || version.starts_with(&format!("{}.", lts)))
}

fn api_platform(platform: &Platform) -> &str {
    match platform.os.as_str() {
        "macos" => "darwin",
        other => other,
    }
}

fn api_arch(platform: &Platform) -> &str {
    match (platform.os.as_str(), platform.arch.as_str()) {
        ("windows", "x64") => "amd64",
        (_, "x64") => "x86_64",
        (_, arch) => arch,
    }
}

fn preferred_ext(platform: &Platform) -> &str {
    if platform.os == "windows" {
        "zip"
    } else {
        &platform.ext
    }
}

pub fn categorize_builds(builds: Vec<DailyBuild>, platform: &Platform) -> RemoteSection {
    let target_platform = api_platform(platform);
    let target_arch = api_arch(platform);
    let preferred_ext = preferred_ext(platform);

    let mut stable = Vec::new();
    let mut daily = Vec::new();

    for build in builds {
        if build.platform != target_platform || build.architecture != target_arch {
            continue;
        }
        if build.file_extension != preferred_ext {
            continue;
        }

        if build.risk_id == "stable" {
            stable.push(build);
        } else {
            daily.push(build);
        }
    }

    stable.sort_by(|a, b| human_sort_version(&b.version, &a.version));
    daily.sort_by_key(|b| Reverse(b.file_mtime));

    RemoteSection { stable, daily }
}

fn normalize_daily_builds(builds: &mut [DailyBuild]) {
    for build in builds {
        if build.platform == "linux" && build.file_extension == "xz" {
            build.file_extension = "tar.xz".to_string();
        }
    }
}

pub async fn fetch_daily_list(client: &Client) -> Result<Vec<DailyBuild>> {
    let response = client
        .get(DAILY_JSON_URL)
        .send()
        .await?
        .error_for_status()
        .context("Failed to fetch daily builds JSON")?;

    let mut builds: Vec<DailyBuild> = response
        .json()
        .await
        .context("Failed to parse daily builds JSON")?;

    normalize_daily_builds(&mut builds);

    Ok(builds)
}

pub async fn fetch_remote_section() -> Result<RemoteSection> {
    let client = Client::builder()
        .timeout(Duration::from_secs(REMOTE_TIMEOUT_SECS))
        .build()
        .context("Failed to build HTTP client")?;

    let platform = crate::os::detect_platform()?;
    let builds = fetch_daily_list(&client).await?;

    Ok(categorize_builds(builds, &platform))
}

pub fn fetch_remote_section_blocking() -> Result<RemoteSection> {
    crate::block_on(fetch_remote_section())
}

pub fn find_match(
    builds: &[DailyBuild],
    version_query: &str,
    platform: &Platform,
) -> Result<DailyBuild> {
    let target_platform = api_platform(platform);
    let target_arch = api_arch(platform);
    let preferred_ext = preferred_ext(platform);

    let mut candidates: Vec<&DailyBuild> = builds
        .iter()
        .filter(|b| {
            if b.platform != target_platform || b.architecture != target_arch {
                return false;
            }

            let version_match = b.version.starts_with(version_query)
                || (version_query == "daily" && b.branch == "main")
                || version_query == format!("{}-{}", b.version, b.risk_id)
                || version_query == format!("{}-{}-{}", b.version, b.risk_id, b.hash);

            if !version_match {
                return false;
            }
            b.file_extension == preferred_ext
        })
        .collect();

    if candidates.is_empty() {
        bail!(
            "No daily build found for version query '{}' on {} ({})",
            version_query,
            platform.os,
            platform.arch
        );
    }

    candidates.sort_by_key(|b| Reverse(b.file_mtime));
    Ok(candidates[0].clone())
}

pub fn human_sort_version(v1: &str, v2: &str) -> Ordering {
    let v1_parts: Vec<&str> = v1.split('.').collect();
    let v2_parts: Vec<&str> = v2.split('.').collect();

    let len = max(v1_parts.len(), v2_parts.len());

    for i in 0..len {
        let p1 = v1_parts.get(i).unwrap_or(&"0");
        let p2 = v2_parts.get(i).unwrap_or(&"0");

        let n1 = p1.parse::<u32>();
        let n2 = p2.parse::<u32>();

        match (n1, n2) {
            (Ok(num1), Ok(num2)) => match num1.cmp(&num2) {
                Ordering::Equal => continue,
                ord => return ord,
            },
            _ => match p1.cmp(p2) {
                Ordering::Equal => continue,
                ord => return ord,
            },
        }
    }
    Ordering::Equal
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_human_sort_version() {
        use std::cmp::Ordering;

        assert_eq!(human_sort_version("3.6.0", "3.6.0"), Ordering::Equal);
        assert_eq!(human_sort_version("3.6.0", "4.0.0"), Ordering::Less);
        assert_eq!(human_sort_version("4.0.0", "3.6.0"), Ordering::Greater);

        assert_eq!(human_sort_version("4.2.0", "4.10.0"), Ordering::Less);
        assert_eq!(human_sort_version("4.10.0", "4.2.0"), Ordering::Greater);

        assert_eq!(human_sort_version("3.6", "3.6.1"), Ordering::Less);
        assert_eq!(human_sort_version("3.6.1", "3.6"), Ordering::Greater);

        assert_eq!(human_sort_version("3.6.a", "3.6.b"), Ordering::Less);
    }

    #[test]
    fn test_is_lts() {
        assert!(is_lts("3.3.21"));
        assert!(is_lts("3.6.0"));
        assert!(is_lts("4.2.10"));
        assert!(is_lts("5.2.0"));
        assert!(!is_lts("2.83.0"));
        assert!(!is_lts("5.0.0"));
        assert!(!is_lts("5.1.0"));
    }

    #[test]
    fn test_normalize_daily_builds() {
        let mut builds = vec![
            DailyBuild {
                url: "url".to_string(),
                version: "5.0".to_string(),
                risk_id: "daily".to_string(),
                branch: "main".to_string(),
                hash: "hash".to_string(),
                platform: "linux".to_string(),
                architecture: "x86_64".to_string(),
                file_name: "blender.tar.xz".to_string(),
                file_mtime: 0,
                file_extension: "xz".to_string(),
                checksum: None,
            },
            DailyBuild {
                url: "url".to_string(),
                version: "5.0".to_string(),
                risk_id: "daily".to_string(),
                branch: "main".to_string(),
                hash: "hash".to_string(),
                platform: "windows".to_string(),
                architecture: "x64".to_string(),
                file_name: "blender.zip".to_string(),
                file_mtime: 0,
                file_extension: "zip".to_string(),
                checksum: None,
            },
        ];

        normalize_daily_builds(&mut builds);

        assert_eq!(builds[0].file_extension, "tar.xz");
        assert_eq!(builds[1].file_extension, "zip");
    }

    #[test]
    fn test_find_match_alias() {
        let builds = vec![DailyBuild {
            url: "url".to_string(),
            version: "4.5.7".to_string(),
            risk_id: "candidate".to_string(),
            branch: "v45".to_string(),
            hash: "f399cca".to_string(),
            platform: "darwin".to_string(),
            architecture: "arm64".to_string(),
            file_name: "blender-4.5.7-candidate.dmg".to_string(),
            file_mtime: 123456,
            file_extension: "dmg".to_string(),
            checksum: None,
        }];

        let platform = Platform {
            os: "macos".to_string(),
            arch: "arm64".to_string(),
            ext: "dmg".to_string(),
        };

        let result = find_match(&builds, "4.5.7-candidate", &platform);
        assert!(result.is_ok(), "Should match with alias");

        let builds_beta = vec![DailyBuild {
            url: "url".to_string(),
            version: "5.1.0".to_string(),
            risk_id: "beta".to_string(),
            branch: "v51".to_string(),
            hash: "94742bf".to_string(),
            platform: "darwin".to_string(),
            architecture: "arm64".to_string(),
            file_name: "blender-5.1.0-beta.dmg".to_string(),
            file_mtime: 123456,
            file_extension: "dmg".to_string(),
            checksum: None,
        }];
        let result = find_match(&builds_beta, "5.1.0-beta", &platform);
        assert!(result.is_ok(), "Should match with beta alias");

        let result = find_match(&builds, "4.5.7", &platform);
        assert!(result.is_ok(), "Should match with version only");

        let result = find_match(&builds, "4.5.7-alpha", &platform);
        assert!(result.is_err());
    }

    #[test]
    fn test_find_match_full_daily_name() {
        let builds = vec![DailyBuild {
            url: "url".to_string(),
            version: "5.2.0".to_string(),
            risk_id: "alpha".to_string(),
            branch: "main".to_string(),
            hash: "f399cca".to_string(),
            platform: "windows".to_string(),
            architecture: "amd64".to_string(),
            file_name: "blender-5.2.0-alpha-windows-x64.zip".to_string(),
            file_mtime: 123456,
            file_extension: "zip".to_string(),
            checksum: None,
        }];

        let platform = Platform {
            os: "windows".to_string(),
            arch: "x64".to_string(),
            ext: "zip".to_string(),
        };

        let full_name = "5.2.0-alpha-f399cca";
        let matched = find_match(&builds, full_name, &platform);
        assert!(matched.is_ok(), "Should match the full daily build name");
        assert_eq!(matched.unwrap().hash, "f399cca");

        let wrong_hash = "5.2.0-alpha-0000000";
        assert!(
            find_match(&builds, wrong_hash, &platform).is_err(),
            "Should not match a different hash"
        );
    }
}
