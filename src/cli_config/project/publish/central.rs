//! Central Portal release bundles and explicit deployment operations.
use super::*;
use openssl::hash::{MessageDigest, hash};
use std::{
    io::{Cursor, Write as _},
    process::Command,
};
use zip::{ZipWriter, write::SimpleFileOptions};

impl Pom {
    pub(super) fn validate(&self) -> Result<()> {
        for value in [
            &self.description,
            &self.url,
            &self.license_name,
            &self.license_url,
            &self.developer_name,
            &self.developer_email,
            &self.scm_url,
            &self.scm_connection,
            &self.scm_developer_connection,
        ] {
            ensure!(
                !value.trim().is_empty()
                    && !value
                        .chars()
                        .any(|c| c.is_control() && !matches!(c, '\n' | '\t' | '\r')),
                "invalid or empty project.pom field"
            );
        }
        Ok(())
    }

    pub(super) fn write(&self, xml: &mut String, name: &str) {
        use quick_xml::escape::escape;
        writeln!(xml,r#"  <name>{name}</name>
  <description>{}</description>
  <url>{}</url>
  <licenses><license><name>{}</name><url>{}</url></license></licenses>
  <developers><developer><name>{}</name><email>{}</email></developer></developers>
  <scm><url>{}</url><connection>{}</connection><developerConnection>{}</developerConnection></scm>"#,
            escape(self.description.as_str()),escape(self.url.as_str()),escape(self.license_name.as_str()),escape(self.license_url.as_str()),
            escape(self.developer_name.as_str()),escape(self.developer_email.as_str()),escape(self.scm_url.as_str()),escape(self.scm_connection.as_str()),escape(self.scm_developer_connection.as_str())).unwrap();
    }
}

pub(super) fn checksums(data: &[u8]) -> Result<Vec<(&'static str, String)>> {
    [
        ("md5", MessageDigest::md5()),
        ("sha1", MessageDigest::sha1()),
        ("sha256", MessageDigest::sha256()),
        ("sha512", MessageDigest::sha512()),
    ]
    .into_iter()
    .map(|(name, algorithm)| {
        let digest = hash(algorithm, data)?;
        Ok((name, digest.iter().map(|b| format!("{b:02x}")).collect()))
    })
    .collect()
}

impl Publication {
    pub(super) fn stage(&self, dir: &str, files: &[(String, &Path)]) -> Result<()> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        for (name, path) in files {
            let mut gpg = Command::new("gpg");
            gpg.args(["--armor", "--detach-sign", "--output", "-"])
                .env_remove("CENTRAL_USERNAME")
                .env_remove("CENTRAL_PASSWORD")
                .env_remove("UNJW_PUBLISH_TOKEN");
            if let Some(key) = &self.signing_key {
                gpg.arg("--local-user").arg(key);
            }
            let signed = gpg
                .arg("--")
                .arg(path)
                .stderr(std::process::Stdio::inherit())
                .output()
                .context("running gpg for Central signing")?;
            ensure!(
                signed.status.success()
                    && signed.stdout.starts_with(b"-----BEGIN PGP SIGNATURE-----"),
                "GPG signing failed for {name}"
            );
            let data = fs::read(path)?;
            zip.start_file(format!("{dir}/{name}"), options)?;
            zip.write_all(&data)?;
            zip.start_file(format!("{dir}/{name}.asc"), options)?;
            zip.write_all(&signed.stdout)?;
            for (ext, digest) in checksums(&data)? {
                zip.start_file(format!("{dir}/{name}.{ext}"), options)?;
                zip.write_all(digest.as_bytes())?;
            }
        }
        let bytes = zip.finish()?.into_inner();
        if let Some(path) = &self.bundle {
            let mut file =
                tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
            file.write_all(&bytes)?;
            file.persist_noclobber(path)
                .with_context(|| format!("saving {}", path.display()))?;
            println!("Saved {}", path.display());
        }
        if self.dry_run {
            println!("Would stage {dir} for manual approval");
            return Ok(());
        }
        let mut random = [0u8; 16];
        openssl::rand::rand_bytes(&mut random)?;
        let boundary = format!("unjw{:032x}", u128::from_be_bytes(random));
        let mut body=format!("--{boundary}\r\nContent-Disposition: form-data; name=\"bundle\"; filename=\"central-bundle.zip\"\r\nContent-Type: application/octet-stream\r\n\r\n").into_bytes();
        body.extend_from_slice(&bytes);
        write!(body, "\r\n--{boundary}--\r\n")?;
        let request = Request::post(format!(
            "{}/api/v1/publisher/upload?publishingType=USER_MANAGED",
            self.repository
        ))
        .header(
            "content-type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(body)?;
        let id = String::from_utf8(send(request, true)?.context("missing deployment ID")?)?;
        let id = id.trim();
        ensure!(component(id), "invalid deployment ID");
        println!("Central deployment {id} submitted for validation (USER_MANAGED)");
        println!("Check with unjw publish --central --status {id}");
        Ok(())
    }
}

pub(super) fn operation(origin: &str, action: &str, id: &str) -> Result<()> {
    ensure!(component(id), "invalid deployment ID");
    let api = format!("{origin}/api/v1/publisher");
    let request = match action {
        "--status" => Request::post(format!("{api}/status?id={id}")),
        "--release" => Request::post(format!("{api}/deployment/{id}")),
        "--drop" => Request::delete(format!("{api}/deployment/{id}")),
        _ => unreachable!(),
    };
    let response = send(request.body(Vec::new())?, true)?;
    if action == "--status" {
        let json: serde_json::Value =
            serde_json::from_slice(&response.context("missing deployment status")?)?;
        let state = json["deploymentState"]
            .as_str()
            .context("missing deployment state")?;
        println!("{}", serde_json::to_string_pretty(&json)?);
        ensure!(state != "FAILED", "Central validation failed");
    } else {
        println!("Central accepted {action} for {id}");
    }
    Ok(())
}
