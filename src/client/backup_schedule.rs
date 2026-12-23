use super::*;

impl NxClient {
    /// List the backup archives kept on the panel host (sudo only).
    ///
    /// `GET /backups`
    pub async fn get_backups(&self) -> NxResult<BackupList> {
        self.send(Method::GET, &["backups"], &Query::new(), None)
            .await?
            .decode()
    }

    /// The scheduled-backup configuration (sudo only).
    ///
    /// `GET /backups/schedule`
    pub async fn get_backup_schedule(&self) -> NxResult<BackupSchedule> {
        self.send(Method::GET, &["backups", "schedule"], &Query::new(), None)
            .await?
            .decode()
    }

    /// Save the scheduled-backup configuration (sudo only).
    ///
    /// `PUT /backups/schedule`
    pub async fn update_backup_schedule(
        &self,
        body: &BackupScheduleInput,
    ) -> NxResult<BackupSchedule> {
        self.send(
            Method::PUT,
            &["backups", "schedule"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }
}
