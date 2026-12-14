use std::io;

use manfil_binding::time::Time;
use manfil_fs::stat::StatKind;

// --- Attrs
pub(super) struct Attrs(pub(super) manfil_fs::engine::Attrs);

impl TryFrom<Attrs> for manfil_sftp::fs::Attrs {
	type Error = ();

	fn try_from(value: Attrs) -> Result<Self, Self::Error> {
		let attrs = Self {
			size:     None,
			uid:      None,
			gid:      None,
			perm:     value.0.mode.map(|m| m.bits() as u32),
			atime:    value.0.atime_dur().map(|d| d.as_secs() as u32),
			mtime:    value.0.mtime_dur().map(|d| d.as_secs() as u32),
			extended: Default::default(),
		};

		if attrs.is_empty() { Err(()) } else { Ok(attrs) }
	}
}

// --- Stat
pub(super) struct Stat(pub(super) manfil_fs::stat::Stat);

impl TryFrom<&manfil_sftp::fs::DirEntry> for Stat {
	type Error = io::Error;

	fn try_from(dent: &manfil_sftp::fs::DirEntry) -> Result<Self, Self::Error> {
		let mut stat = Self::try_from((dent.name(), dent.attrs()))?;
		stat.0.nlink = dent.nlink().unwrap_or_default();
		Ok(stat)
	}
}

impl TryFrom<(&[u8], &manfil_sftp::fs::Attrs)> for Stat {
	type Error = io::Error;

	fn try_from((name, attrs): (&[u8], &manfil_sftp::fs::Attrs)) -> Result<Self, Self::Error> {
		let kind = if name.starts_with(b".") { StatKind::HIDDEN } else { StatKind::empty() };

		Ok(Self(manfil_fs::stat::Stat {
			kind,
			mode: StatMode::try_from(attrs)?.0,
			len: attrs.size.unwrap_or(0),
			atime: attrs.atime.map(Time::from),
			btime: None,
			ctime: None,
			mtime: attrs.mtime.map(Time::from),
			dev: 0,
			ino: 0,
			uid: attrs.uid.unwrap_or(0),
			gid: attrs.gid.unwrap_or(0),
			nlink: 0,
		}))
	}
}

// --- StatMode
pub(super) struct StatMode(pub(super) manfil_fs::stat::StatMode);

impl TryFrom<&manfil_sftp::fs::Attrs> for StatMode {
	type Error = io::Error;

	fn try_from(attrs: &manfil_sftp::fs::Attrs) -> Result<Self, Self::Error> {
		manfil_fs::stat::StatMode::try_from(attrs.perm.unwrap_or_default() as u16)
			.map(Self)
			.map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
	}
}
