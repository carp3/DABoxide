//! Finds a station's entry: a name lookup, a list of stations from the broadcaster's
//! server, and the best logo from that list (ETSI TS 102 818).

use daboxide_core::{Image, StationInfo};
use hickory_resolver::TokioResolver;
use hickory_resolver::proto::rr::{RData, RecordType};
use std::collections::HashMap;
use std::io::Read;
use std::time::Duration;
use tokio::runtime::{Builder, Runtime};
use url::Url;

const PATIENCE: Duration = Duration::from_secs(10);
const LARGEST_LIST: u64 = 8 << 20;
const LARGEST_IMAGE: u64 = 2 << 20;
/// Logos are shown up to this large, in pixels on a sharp display.
const WANTED: u32 = 480;

/// The numbers that identify a station worldwide, in hexadecimal.
#[derive(Debug, PartialEq, Eq)]
pub struct Address {
    /// "Global country code": the country digit and the extended country code.
    country: String,
    ensemble: String,
    service: String,
}

impl Address {
    pub fn of(station: &StationInfo) -> Option<Self> {
        // Longer numbers belong to data services.
        let id = u16::try_from(station.id).ok()?;
        (station.country != 0 && station.ensemble_id != 0).then(|| Self {
            country: format!("{:x}{:02x}", id >> 12, station.country),
            ensemble: format!("{:04x}", station.ensemble_id),
            service: format!("{id:04x}"),
        })
    }

    fn domain(&self) -> String {
        let Self {
            country,
            ensemble,
            service,
        } = self;
        format!("0.{service}.{ensemble}.{country}.dab.radiodns.org.")
    }

    /// How the station is named in the broadcaster's list.
    fn bearer(&self) -> String {
        let Self {
            country,
            ensemble,
            service,
        } = self;
        format!("dab:{country}.{ensemble}.{service}.0")
    }
}

/// The internet cannot be reached.
#[derive(Debug)]
pub struct Offline;

pub struct Directory {
    runtime: Runtime,
    resolver: TokioResolver,
    web: ureq::Agent,
    /// Station lists that were already loaded, by the broadcaster's domain.
    lists: HashMap<String, Option<(Url, String)>>,
}

impl Directory {
    pub fn new() -> Option<Self> {
        let runtime = Builder::new_current_thread().enable_all().build().ok()?;
        let resolver = runtime
            .block_on(async { TokioResolver::builder_tokio()?.build() })
            .ok()?;
        let web = ureq::Agent::config_builder().timeout_global(Some(PATIENCE));
        #[cfg(windows)]
        let web = web.tls_config(
            ureq::tls::TlsConfig::builder()
                .provider(ureq::tls::TlsProvider::NativeTls)
                .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                .build(),
        );
        let web = web.build().into();
        Some(Self {
            runtime,
            resolver,
            web,
            lists: HashMap::new(),
        })
    }

    /// The address of the station's logo, if it has one.
    pub fn logo(&mut self, station: &Address) -> Result<Option<Url>, Offline> {
        let Some(domain) = self.look_up(&station.domain(), RecordType::CNAME)?.pop() else {
            return Ok(None);
        };
        let RData::CNAME(domain) = domain else {
            return Ok(None);
        };
        let domain = domain.0.to_ascii();
        if !self.lists.contains_key(&domain) {
            let list = self.list(&domain)?;
            self.lists.insert(domain.clone(), list);
        }
        let found = self.lists.get(&domain).and_then(Option::as_ref);
        Ok(found.and_then(|(base, list)| logo_in(list, base, &station.bearer())))
    }

    /// Loads the broadcaster's list of stations.
    fn list(&self, domain: &str) -> Result<Option<(Url, String)>, Offline> {
        // Encrypted if possible, and the previous version of the standard last.
        for (service, scheme, path) in [
            ("_radiospi", "https", "radiodns/spi/3.1/SI.xml"),
            ("_radioepg", "http", "radiodns/spi/3.1/SI.xml"),
            ("_radioepg", "http", "radiodns/epg/XSI.xml"),
        ] {
            let name = format!("{service}._tcp.{domain}");
            for record in self.look_up(&name, RecordType::SRV)? {
                let RData::SRV(server) = record else { continue };
                let host = server.target.to_ascii();
                let host = host.trim_end_matches('.');
                let url = format!("{scheme}://{host}:{}/{path}", server.port);
                let Ok(url) = Url::parse(&url) else { continue };
                if let Some(data) = self.load(&url, LARGEST_LIST) {
                    return Ok(Some((url, String::from_utf8_lossy(&data).into_owned())));
                }
            }
        }
        Ok(None)
    }

    /// Nothing found is an empty answer, not an error.
    fn look_up(&self, name: &str, kind: RecordType) -> Result<Vec<RData>, Offline> {
        let answer = self.runtime.block_on(async {
            tokio::time::timeout(PATIENCE, self.resolver.lookup(name, kind)).await
        });
        match answer {
            Ok(Ok(found)) => Ok(found
                .answers()
                .iter()
                .filter(|r| r.record_type() == kind)
                .map(|r| r.data.clone())
                .collect()),
            Ok(Err(e)) if e.is_no_records_found() => Ok(Vec::new()),
            _ => Err(Offline),
        }
    }

    fn load(&self, url: &Url, most: u64) -> Option<Vec<u8>> {
        let mut reply = self.web.get(url.as_str()).call().ok()?;
        let mut data = Vec::new();
        let read = reply.body_mut().as_reader().take(most + 1);
        let length = { read }.read_to_end(&mut data).ok()?;
        (length as u64 <= most).then_some(data)
    }

    pub fn image(&self, url: &Url) -> Option<Image> {
        Image::from_file(self.load(url, LARGEST_IMAGE)?)
    }
}

/// Finds the best logo for a station in a list.
fn logo_in(list: &str, base: &Url, bearer: &str) -> Option<Url> {
    let list = roxmltree::Document::parse(list).ok()?;
    let service = list.descendants().find(|n| {
        n.tag_name().name() == "service"
            && n.children().any(|b| {
                // Older lists use other names for the same thing.
                matches!(b.tag_name().name(), "bearer" | "serviceID")
                    && b.attribute("id")
                        .is_some_and(|id| id.eq_ignore_ascii_case(bearer))
            })
    })?;
    service
        .children()
        .filter(|n| n.tag_name().name() == "mediaDescription")
        .flat_map(|n| n.children())
        .filter(|n| n.tag_name().name() == "multimedia")
        .filter_map(|n| {
            let kind = n.attribute("type").unwrap_or_default();
            let size = |name| n.attribute(name).and_then(|v| v.parse::<u32>().ok());
            let (width, height) = match kind {
                "logo_colour_square" => (32, 32),
                "logo_colour_rectangle" => (112, 32),
                _ => (size("width")?, size("height")?),
            };
            let mime = n.attribute("mimeValue").unwrap_or("image/png");
            // Tiny or very wide logos look worse than our own tile.
            let usable = matches!(mime, "image/png" | "image/jpeg")
                && height >= 64
                && width >= height
                && width <= 2 * height;
            let url = base.join(n.attribute("url")?).ok()?;
            let web = matches!(url.scheme(), "http" | "https");
            let missing = WANTED.saturating_sub(height);
            let excess = height.saturating_sub(WANTED);
            (usable && web).then_some(((width != height, missing, excess), url))
        })
        .min_by_key(|(order, _)| *order)
        .map(|(_, url)| url)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"<?xml version="1.0"?>
<serviceInformation xmlns="http://www.worlddab.org/schemas/spi/33"><services>
<service><bearer id="dab:ce1.c181.c221.0"/><mediaDescription>
<multimedia type="logo_unrestricted" url="other.png" width="600" height="600"/></mediaDescription></service>
<service><shortName>Oxide</shortName><bearer id="fm:de0.d313.09850"/><bearer id="dab:DE0.1059.d313.0" cost="20"/>
<mediaDescription><multimedia type="logo_colour_square" url="/32.png"/></mediaDescription>
<mediaDescription><multimedia type="logo_unrestricted" url="/128.png" width="128" height="128" mimeValue="image/png"/></mediaDescription>
<mediaDescription><multimedia type="logo_unrestricted" url="/600.png" width="600" height="600" mimeValue="image/png"/></mediaDescription>
<mediaDescription><multimedia type="logo_unrestricted" url="/wide.png" width="320" height="240" mimeValue="image/png"/></mediaDescription>
<mediaDescription><multimedia type="logo_unrestricted" url="/600.svg" width="600" height="600" mimeValue="image/svg+xml"/></mediaDescription>
</service></services></serviceInformation>"#;

    fn station(id: u32) -> StationInfo {
        serde_json::from_value(serde_json::json!({
            "id": id, "name": "Radio Oxide", "channel": "10A", "ensemble": "Test",
            "codec": "dab-plus", "bitrate": 80, "ensemble_id": 0x1059, "country": 0xE0,
        }))
        .unwrap()
    }

    #[test]
    fn finds_the_best_logo() {
        let address = Address::of(&station(0xD313)).unwrap();
        assert_eq!(address.domain(), "0.d313.1059.de0.dab.radiodns.org.");
        let base = Url::parse("http://example.org:80/radiodns/spi/3.1/SI.xml").unwrap();
        let logo = logo_in(LIST, &base, &address.bearer()).unwrap();
        assert_eq!(logo.as_str(), "http://example.org/600.png");
        assert_eq!(logo_in(LIST, &base, "dab:de0.1059.d314.0"), None);
        assert_eq!(Address::of(&station(0xE0D0_1234)), None);
        assert_eq!(logo_in("not a list", &base, "x"), None);
    }

    /// Needs the internet: `cargo test -p daboxide-radiodns -- --ignored`.
    /// `RADIODNS_STATION` is a country, ensemble and service, such as `de0.1059.d313`.
    #[test]
    #[ignore = "needs the internet"]
    fn asks_the_real_directory() {
        let stations = std::env::var("RADIODNS_STATION").unwrap();
        let mut directory = Directory::new().unwrap();
        for station in stations.split(' ') {
            let parts: Vec<_> = station.split('.').map(String::from).collect();
            let address = Address {
                country: parts[0].clone(),
                ensemble: parts[1].clone(),
                service: parts[2].clone(),
            };
            let url = directory.logo(&address);
            let image = url.as_ref().ok().and_then(Option::as_ref);
            let image = image.and_then(|url| directory.image(url));
            println!("{station}: {url:?} {image:?}");
        }
    }
}
