use std::{io, path::PathBuf, pin::Pin};

use manfil_shared::{
	path::PathBufDyn,
	strand::{StrandBuf, StrandCow, AsStrand},
	url::{AsUrl, Url, UrlBuf, UrlCow, UrlLike},
};
use tokio::{io::{AsyncRead, AsyncSeek, AsyncWrite, ReadBuf}, sync::mpsc};

use manfil_fs::VINBOX_FS;
use vinbox_fs::EntryKind;

use crate::{
	engine::{Attrs, Capabilities, Engine, DirReader, FileBuilder, FileHolder, Transit},
	file::{File, FileExtra},
	identity::Sameness,
	remover::{Delta, Removal},
	stat::{Stat, StatType},
};

/// File handle for Vinbox engine.
/// `vinbox_fs` does not yet expose byte-level file I/O, so reads and writes fail
/// with `Unsupported` until the crate gains those APIs.
#[derive(Debug)]
pub struct VinboxFile {
	url: UrlBuf,
}

impl AsyncRead for VinboxFile {
	fn poll_read(
		self: Pin<&mut Self>,
		_cx: &mut std::task::Context<'_>,
		_buf: &mut ReadBuf<'_>,
	) -> std::task::Poll<io::Result<()>> {
		Err(io::Error::new(io::ErrorKind::Unsupported, "Vinbox tidak mendukung file read")).into()
	}
}

impl AsyncWrite for VinboxFile {
	fn poll_write(
		self: Pin<&mut Self>,
		_cx: &mut std::task::Context<'_>,
		_buf: &[u8],
	) -> std::task::Poll<io::Result<usize>> {
		Err(io::Error::new(io::ErrorKind::Unsupported, "Vinbox tidak mendukung file write")).into()
	}

	fn poll_flush(self: Pin<&mut Self>, _cx: &mut std::task::Context<'_>) -> std::task::Poll<io::Result<()>> {
		Ok(()).into()
	}

	fn poll_shutdown(self: Pin<&mut Self>, _cx: &mut std::task::Context<'_>) -> std::task::Poll<io::Result<()>> {
		Ok(()).into()
	}
}

impl AsyncSeek for VinboxFile {
	fn start_seek(self: Pin<&mut Self>, _pos: std::io::SeekFrom) -> io::Result<()> {
		Err(io::Error::new(io::ErrorKind::Unsupported, "Vinbox tidak mendukung file seek"))
	}

	fn poll_complete(self: Pin<&mut Self>, _cx: &mut std::task::Context<'_>) -> std::task::Poll<io::Result<u64>> {
		Err(io::Error::new(io::ErrorKind::Unsupported, "Vinbox tidak mendukung file seek")).into()
	}
}

impl AsUrl for VinboxFile {
	fn as_url(&self) -> Url<'_> { self.url.as_url() }
}

impl UrlLike for VinboxFile {}

/// Demand builder for Vinbox engine.
/// Returns `VinboxFile` which errors on all I/O operations since `vinbox_fs`
/// does not yet expose byte-level file I/O.
#[derive(Clone, Copy, Default)]
pub struct VinboxDemand;

impl FileBuilder for VinboxDemand {
	type File = VinboxFile;

	fn append(&mut self, _append: bool) -> &mut Self { self }

	fn attrs<A>(&mut self, _attrs: A) -> &mut Self
	where
		A: Into<Attrs>,
	{
		let _ = _attrs.into();
		self
	}

	fn create(&mut self, _create: bool) -> &mut Self { self }

	fn create_new(&mut self, _create_new: bool) -> &mut Self { self }

	async fn open<U>(&self, url: U) -> io::Result<Self::File>
	where
		U: AsUrl,
	{
		Ok(VinboxFile { url: UrlBuf::from(url.as_url()) })
	}

	fn read(&mut self, _read: bool) -> &mut Self { self }

	fn truncate(&mut self, _truncate: bool) -> &mut Self { self }

	fn write(&mut self, _write: bool) -> &mut Self { self }
}

/// Directory reader for Vinbox engine.
/// Wraps `vinbox_fs::list_entries` results.
#[derive(Debug)]
pub struct VinboxReadDir {
	parent:  String,
	entries: Vec<vinbox_fs::EntryInfo>,
	index:   usize,
}

impl VinboxReadDir {
	pub fn new(parent: String, entries: Vec<vinbox_fs::EntryInfo>) -> Self {
		Self { parent, entries, index: 0 }
	}
}

impl DirReader for VinboxReadDir {
	type Entry = VinboxDirEntry;

	async fn next(&mut self) -> io::Result<Option<Self::Entry>> {
		if self.index < self.entries.len() {
			let entry = self.entries[self.index].clone();
			self.index += 1;
			Ok(Some(VinboxDirEntry::new(self.parent.clone(), entry)))
		} else {
			Ok(None)
		}
	}
}

/// Directory entry for Vinbox engine.
#[derive(Debug, Clone)]
pub struct VinboxDirEntry {
	parent: String,
	info:   vinbox_fs::EntryInfo,
}

impl VinboxDirEntry {
	pub fn new(parent: String, info: vinbox_fs::EntryInfo) -> Self {
		Self { parent, info }
	}

	fn virtual_path(&self) -> String {
		if self.parent.ends_with('/') {
			format!("{}{name}", self.parent, name = self.info.name)
		} else {
			format!("{}/{name}", self.parent, name = self.info.name)
		}
	}
}

impl FileHolder for VinboxDirEntry {
	async fn file(&self) -> io::Result<File> {
		let lstat = self.lstat().await?;
		let url = self.url();
		Ok(File { url: url.clone(), stat: lstat.clone(), extra: FileExtra::new(lstat, None, None) })
	}

	async fn file_type(&self) -> io::Result<StatType> {
		Ok(match self.info.kind {
			EntryKind::Directory => StatType::Dir,
			EntryKind::File => StatType::File,
		})
	}

	async fn lstat(&self) -> io::Result<Stat> {
		let r#type = match self.info.kind {
			EntryKind::Directory => StatType::Dir,
			EntryKind::File => StatType::File,
		};
		let path = PathBuf::from(self.virtual_path());
		Ok(Stat::from_dummy(path, Some(r#type)))
	}

	fn name(&self) -> StrandCow<'_> { StrandCow::Owned(StrandBuf::from(self.info.name.clone())) }

	fn path(&self) -> PathBufDyn { PathBufDyn::from(PathBuf::from(self.virtual_path())) }

	fn url(&self) -> UrlBuf { UrlBuf::from(PathBuf::from(self.virtual_path())) }
}

#[derive(Clone)]
pub struct Vinbox<'a> {
	url:           Url<'a>,
	virtual_path:  String,
}

impl AsUrl for Vinbox<'_> {
	fn as_url(&self) -> Url<'_> { self.url }
}

impl UrlLike for Vinbox<'_> {}

impl<'a> Engine for Vinbox<'a> {
	type Demand = VinboxDemand;
	type File = VinboxFile;
	type Me<'b> = Vinbox<'b>;
	type ReadDir = VinboxReadDir;
	type UrlCow = UrlCow<'a>;

	async fn absolute(&self) -> io::Result<Self::UrlCow> {
		Ok(self.url.to_owned().into())
	}

	async fn canonicalize(&self) -> io::Result<UrlBuf> {
		Ok(UrlBuf::from(PathBuf::from(self.virtual_path.clone())))
	}

	async fn capabilities(&self) -> io::Result<Capabilities> {
		Ok(Capabilities::for_kind(manfil_shared::auth::AuthKind::Regular))
	}

	async fn casefold(&self) -> io::Result<UrlBuf> {
		Ok(self.url.to_owned())
	}

	async fn copy_from(&self, from: Url<'_>, _attrs: Attrs, _replace: bool) -> io::Result<Transit> {
		let fs = VINBOX_FS.get().ok_or_else(|| io::Error::other("VinboxFs belum diinisialisasi"))?;
		let source = extract_virtual_path(from);
		fs.copy_entries(&source, &self.virtual_path).await
			.map_err(|e| io::Error::other(format!("Gagal menyalin: {e}")))?;
		Ok(Transit::completed())
	}

	async fn copy_to(&self, to: Url<'_>, _attrs: Attrs, _replace: bool) -> io::Result<Transit> {
		let fs = VINBOX_FS.get().ok_or_else(|| io::Error::other("VinboxFs belum diinisialisasi"))?;
		let target = extract_virtual_path(to.as_url());
		fs.copy_entries(&self.virtual_path, &target).await
			.map_err(|e| io::Error::other(format!("Gagal menyalin: {e}")))?;
		Ok(Transit::completed())
	}

	async fn create_dir(&self) -> io::Result<()> {
		let fs = VINBOX_FS.get().ok_or_else(|| io::Error::other("VinboxFs belum diinisialisasi"))?;
		fs.create_entry(&self.virtual_path, EntryKind::Directory).await
			.map_err(|e| io::Error::other(format!("Gagal membuat direktori: {e}")))
	}

	async fn create_file(&self) -> io::Result<Self::File> {
		let fs = VINBOX_FS.get().ok_or_else(|| io::Error::other("VinboxFs belum diinisialisasi"))?;
		fs.create_entry(&self.virtual_path, EntryKind::File).await
			.map_err(|e| io::Error::other(format!("Gagal membuat file: {e}")))?;
		Ok(VinboxFile { url: UrlBuf::from(PathBuf::from(self.virtual_path.clone())) })
	}

	async fn create_file_new(&self) -> io::Result<Self::File> {
		let fs = VINBOX_FS.get().ok_or_else(|| io::Error::other("VinboxFs belum diinisialisasi"))?;
		if fs.get_entry_info(&self.virtual_path).await.is_ok() {
			return Err(io::Error::new(io::ErrorKind::AlreadyExists, "File sudah ada"));
		}
		self.create_file().await
	}

	async fn hardlink<P>(&self, _to: P, _follow: bool, _force: bool) -> io::Result<()>
	where
		P: manfil_shared::path::DynPath,
	{
		Err(io::Error::new(io::ErrorKind::Unsupported, "Vinbox tidak mendukung hardlink"))
	}

	async fn lstat(&self) -> io::Result<Stat> {
		let fs = VINBOX_FS.get().ok_or_else(|| io::Error::other("VinboxFs belum diinisialisasi"))?;
		let info = fs.get_entry_info(&self.virtual_path).await
			.map_err(|e| io::Error::other(format!("Gagal mendapatkan metadata: {e}")))?;
		let r#type = match info.kind {
			EntryKind::Directory => StatType::Dir,
			EntryKind::File => StatType::File,
		};
		let path = PathBuf::from(self.virtual_path.clone());
		Ok(Stat::from_dummy(path, Some(r#type)))
	}

	async fn move_from(&self, from: Url<'_>, _attrs: Attrs, _follow: bool) -> io::Result<Transit> {
		let fs = VINBOX_FS.get().ok_or_else(|| io::Error::other("VinboxFs belum diinisialisasi"))?;
		let source = extract_virtual_path(from);
		fs.paste_entries(&source, &self.virtual_path).await
			.map_err(|e| io::Error::other(format!("Gagal memindahkan: {e}")))?;
		Ok(Transit::completed())
	}

	async fn move_to(&self, to: Url<'_>, _attrs: Attrs, _follow: bool) -> io::Result<Transit> {
		let fs = VINBOX_FS.get().ok_or_else(|| io::Error::other("VinboxFs belum diinisialisasi"))?;
		let target = extract_virtual_path(to.as_url());
		fs.paste_entries(&self.virtual_path, &target).await
			.map_err(|e| io::Error::other(format!("Gagal memindahkan: {e}")))?;
		Ok(Transit::completed())
	}

	async fn new<'b>(url: Url<'b>) -> io::Result<Self::Me<'b>> {
		let virtual_path = extract_virtual_path(url.as_url());
		Ok(Self::Me { url, virtual_path })
	}

	async fn prepare(&self, _from: Url<'_>, _stat: Stat, _force: bool) -> io::Result<UrlBuf> {
		Ok(self.url.to_owned())
	}

	async fn read_dir(self) -> io::Result<Self::ReadDir> {
		let fs = VINBOX_FS.get().ok_or_else(|| io::Error::other("VinboxFs belum diinisialisasi"))?;
		let entries = fs.list_entries(&self.virtual_path).await
			.map_err(|e| io::Error::other(format!("Gagal membaca direktori: {e}")))?;
		Ok(VinboxReadDir::new(self.virtual_path.clone(), entries))
	}

	async fn read_link(&self) -> io::Result<PathBufDyn> {
		Err(io::Error::new(io::ErrorKind::Unsupported, "Vinbox tidak mendukung symlink"))
	}

	async fn remove_dir(&self) -> io::Result<()> {
		let fs = VINBOX_FS.get().ok_or_else(|| io::Error::other("VinboxFs belum diinisialisasi"))?;
		fs.remove_entries(&self.virtual_path).await
			.map_err(|e| io::Error::other(format!("Gagal menghapus direktori: {e}")))
	}

	async fn remove_dir_all(&self) -> io::Result<Removal> {
		let path = self.virtual_path.clone();
		let (tx, rx) = mpsc::channel(1);
		let handle = tokio::spawn(async move {
			let result = async {
				let fs = VINBOX_FS.get().ok_or_else(|| io::Error::other("VinboxFs belum diinisialisasi"))?;
				fs.remove_entries(&path).await.map(|_| Delta::from(1))
			}
			.await;
			let _ = tx
				.send(result.map_err(|e| io::Error::other(format!("Gagal menghapus direktori: {e}"))))
				.await;
		});
		Ok(Removal::new(rx, handle))
	}

	async fn remove_file(&self) -> io::Result<()> {
		let fs = VINBOX_FS.get().ok_or_else(|| io::Error::other("VinboxFs belum diinisialisasi"))?;
		fs.remove_entries(&self.virtual_path).await
			.map_err(|e| io::Error::other(format!("Gagal menghapus file: {e}")))
	}

	async fn rename<U>(&self, to: U) -> io::Result<UrlBuf>
	where
		U: AsUrl,
	{
		let fs = VINBOX_FS.get().ok_or_else(|| io::Error::other("VinboxFs belum diinisialisasi"))?;
		let target = extract_virtual_path(to.as_url());
		fs.rename_entry(&self.virtual_path, &target).await
			.map_err(|e| io::Error::other(format!("Gagal mengganti nama: {e}")))?;
		Ok(UrlBuf::from(PathBuf::from(target)))
	}

	async fn same_entry(&self, _other: Url<'_>) -> io::Result<Sameness> {
		Ok(Sameness::Unknown)
	}

	async fn same_file(&self, _other: Url<'_>) -> io::Result<Sameness> {
		Ok(Sameness::Unknown)
	}

	async fn set_attrs(&self, _attrs: Attrs) -> io::Result<()> {
		Err(io::Error::new(io::ErrorKind::Unsupported, "Vinbox tidak mendukung perubahan atribut"))
	}

	async fn stat(&self) -> io::Result<Stat> {
		self.lstat().await
	}

	async fn symlink_dir<S>(&self, _original: S, _force: bool) -> io::Result<()>
	where
		S: AsStrand,
	{
		Err(io::Error::new(io::ErrorKind::Unsupported, "Vinbox tidak mendukung symlink"))
	}

	async fn symlink_file<S>(&self, _original: S, _force: bool) -> io::Result<()>
	where
		S: AsStrand,
	{
		Err(io::Error::new(io::ErrorKind::Unsupported, "Vinbox tidak mendukung symlink"))
	}

	async fn trash(&self) -> io::Result<()> {
		Err(io::Error::new(io::ErrorKind::Unsupported, "Vinbox tidak mendukung tong sampah"))
	}

	async fn write<C>(&self, _contents: C) -> io::Result<()>
	where
		C: AsRef<[u8]>,
	{
		Err(io::Error::new(io::ErrorKind::Unsupported, "Vinbox tidak mendukung write"))
	}
}

impl<'a> Vinbox<'a> {
	pub fn is_virtual_url(url: &Url<'_>) -> bool {
		let path = url.loc().to_string_lossy();
		path.starts_with("/User PC/") || path.starts_with("/System/") || path == "/User PC" || path == "/System"
	}
}

/// Extract the virtual path from a URL.
fn extract_virtual_path(url: Url<'_>) -> String {
	url.loc().to_string_lossy().into_owned()
}
