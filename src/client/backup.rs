use super::*;

const CONFIRM_RESTORE: &str = "replace-database";
const PASSPHRASE_HEADER: &str = "x-backup-passphrase";

fn passphrase_header(passphrase: Option<&str>) -> Vec<(&'static str, &str)> {
    passphrase
        .map(|value| (PASSPHRASE_HEADER, value))
        .into_iter()
        .collect()
}

fn archive_body(archive: Vec<u8>) -> Option<Payload> {
    Some(Payload {
        content_type: "application/gzip",
        bytes: archive,
    })
}

impl BackupContents {
    fn query(self) -> Query {
        Query::new()
            .set("history", self.history)
            .set("audit", self.audit)
    }
}

impl RestoreOptions {
    fn query(self) -> Query {
        Query::new()
            .set("confirm", CONFIRM_RESTORE)
            .opt("keep_web_settings", self.keep_web_settings)
            .opt("keep_license", self.keep_license)
    }
}

/// An archive carries every credential the panel holds; pass a passphrase to encrypt it.
/// Large archives may need a longer [`HttpOptions::timeout`].
impl NxClient {
    /// Download a database backup.
    ///
    /// `GET /backup`
    pub async fn download_backup(
        &self,
        contents: BackupContents,
        passphrase: Option<&str>,
    ) -> NxResult<Vec<u8>> {
        self.send_with(
            Method::GET,
            &["backup"],
            &contents.query(),
            None,
            &passphrase_header(passphrase),
        )
        .await
        .map(|response| response.body)
    }

    /// Read what an archive holds without restoring it.
    ///
    /// `POST /backup/preview`
    pub async fn preview_backup(
        &self,
        archive: Vec<u8>,
        passphrase: Option<&str>,
    ) -> NxResult<BackupPreview> {
        self.send_with(
            Method::POST,
            &["backup", "preview"],
            &Query::new(),
            archive_body(archive),
            &passphrase_header(passphrase),
        )
        .await?
        .decode()
    }

    /// Replace the panel's whole database with an archive and restart it. Closed to API
    /// tokens.
    ///
    /// `POST /backup/restore`
    pub async fn restore_backup(
        &self,
        archive: Vec<u8>,
        passphrase: Option<&str>,
        options: RestoreOptions,
    ) -> NxResult<BackupRestore> {
        self.send_with(
            Method::POST,
            &["backup", "restore"],
            &options.query(),
            archive_body(archive),
            &passphrase_header(passphrase),
        )
        .await?
        .decode()
    }

    /// Take a backup into the panel's backup directory.
    ///
    /// `POST /backups`
    pub async fn create_backup(
        &self,
        contents: BackupContents,
        passphrase: Option<&str>,
    ) -> NxResult<BackupFile> {
        self.send_with(
            Method::POST,
            &["backups"],
            &contents.query(),
            None,
            &passphrase_header(passphrase),
        )
        .await?
        .decode()
    }

    /// Download a stored archive.
    ///
    /// `GET /backups/{name}`
    pub async fn download_stored_backup(&self, name: &str) -> NxResult<Vec<u8>> {
        self.send(Method::GET, &["backups", name], &Query::new(), None)
            .await
            .map(|response| response.body)
    }

    /// Delete a stored archive.
    ///
    /// `DELETE /backups/{name}`
    pub async fn delete_stored_backup(&self, name: &str) -> NxResult<()> {
        self.send(Method::DELETE, &["backups", name], &Query::new(), None)
            .await
            .map(|_| ())
    }

    /// Read what a stored archive holds.
    ///
    /// `POST /backups/{name}/preview`
    pub async fn preview_stored_backup(
        &self,
        name: &str,
        passphrase: Option<&str>,
    ) -> NxResult<BackupPreview> {
        self.send_with(
            Method::POST,
            &["backups", name, "preview"],
            &Query::new(),
            None,
            &passphrase_header(passphrase),
        )
        .await?
        .decode()
    }

    /// Replace the panel's whole database with a stored archive and restart it. Closed to API
    /// tokens.
    ///
    /// `POST /backups/{name}/restore`
    pub async fn restore_stored_backup(
        &self,
        name: &str,
        passphrase: Option<&str>,
        options: RestoreOptions,
    ) -> NxResult<BackupRestore> {
        self.send_with(
            Method::POST,
            &["backups", name, "restore"],
            &options.query(),
            None,
            &passphrase_header(passphrase),
        )
        .await?
        .decode()
    }

    /// Read an archive on a panel that is still in its first-run setup.
    ///
    /// `POST /setup/backup/preview`
    pub async fn preview_setup_backup(
        &self,
        setup_token: &str,
        archive: Vec<u8>,
        passphrase: Option<&str>,
    ) -> NxResult<BackupPreview> {
        self.send_with(
            Method::POST,
            &["setup", "backup", "preview"],
            &Query::new().set("t", setup_token),
            archive_body(archive),
            &passphrase_header(passphrase),
        )
        .await?
        .decode()
    }

    /// Set a new panel up from an archive.
    ///
    /// `POST /setup/backup/restore`
    pub async fn restore_setup_backup(
        &self,
        setup_token: &str,
        archive: Vec<u8>,
        passphrase: Option<&str>,
    ) -> NxResult<BackupRestore> {
        self.send_with(
            Method::POST,
            &["setup", "backup", "restore"],
            &RestoreOptions::default().query().set("t", setup_token),
            archive_body(archive),
            &passphrase_header(passphrase),
        )
        .await?
        .decode()
    }

    /// Send a file to the panel's Telegram backup chat.
    ///
    /// `POST /services/backup_telegram/document`
    pub async fn send_backup_document(&self, name: &str, file: Vec<u8>) -> NxResult<SentDocument> {
        self.send(
            Method::POST,
            &["services", "backup_telegram", "document"],
            &Query::new().set("name", name),
            Some(Payload {
                content_type: "application/octet-stream",
                bytes: file,
            }),
        )
        .await?
        .decode()
    }
}
