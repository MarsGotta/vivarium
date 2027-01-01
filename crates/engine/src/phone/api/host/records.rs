//! What she did on the phone that the desktop keeps in a work's hidden files, written in the Mac's record with the
//! desktop's own functions, once.

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::phone::ai::{guard, refusal, remember, seen};
use crate::phone::host::ai::{AiContext, AiReply};
use crate::phone::records::{PhoneRecord, part_of, part_record, sound};
use crate::store::{self, Directory, Moment};

impl Engine {
    /// Writes one record of the phone with the desktop's own functions, once for each of the phone's ids.
    pub(crate) fn phone_record(
        &self,
        context: &AiContext<'_>,
        id: &str,
        record: PhoneRecord,
    ) -> AiReply {
        let _starting = guard(&self.phone_ai.starting);
        if seen(context.folder, id).is_some() {
            return AiReply::Recorded { repeated: true };
        }
        if !sound(&record) {
            return AiReply::refused("invalid");
        }
        match self.write_record(record) {
            Ok(wrote) => {
                remember(context.folder, id, "record");
                if wrote {
                    self.version(Moment::Now);
                }
                AiReply::Recorded { repeated: !wrote }
            }
            Err(error) => refusal(&error),
        }
    }

    fn write_record(&self, record: PhoneRecord) -> Result<bool, EngineError> {
        match record {
            PhoneRecord::Ignore { work_id, edit } => {
                self.ignore_spelling(&work_id, edit)?;
                Ok(true)
            }
            PhoneRecord::KeepAlias { work_id, alias } => {
                self.keep_alias(&work_id, &alias)?;
                Ok(true)
            }
            PhoneRecord::Unread {
                path,
                reason,
                trigger,
                ..
            } => {
                let (work, branch) =
                    part_of(&path).ok_or_else(|| EngineError::Invalid(path.clone()))?;
                self.record_unread(work, branch, (reason, trigger))?;
                Ok(true)
            }
            in_part => self.write_part_record(in_part),
        }
    }

    /// Writes a record about a part in its work's decision log, as the desktop writes it, under the work's review lock.
    fn write_part_record(&self, record: PhoneRecord) -> Result<bool, EngineError> {
        let path = record.path().unwrap_or_default().to_owned();
        let (work_id, branch) = part_of(&path).ok_or_else(|| EngineError::Invalid(path.clone()))?;
        let mut state = self.state();
        let work = state.work(work_id)?;
        let _files = store::review::lock_at(&Directory::open(&work)?)?;
        part_record(&mut state.store, &work, branch, record)
    }
}
