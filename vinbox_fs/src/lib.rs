use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

const CANDIDATES: &[&str] = &["win_vinbox", "lin_vinbox", "mac_vinbox", "vinboxOS"];

const USER_PC_REAL: &str = "User PC";
const SYSTEM_REAL: &str = "System";

const USER_PC_VIRTUAL: &str = "/User PC";
const SYSTEM_VIRTUAL: &str = "/System";

pub struct VinboxFs {
	root: PathBuf,
}

impl VinboxFs {
	pub fn new() -> Result<Self> {
		let root = Self::detect_root()?;
		Ok(Self { root })
	}

	fn detect_root() -> Result<PathBuf> {
		let exe_dir = std::env::current_exe()
			.ok()
			.and_then(|p| p.parent().map(|p| p.to_path_buf()));

		let mut dirs_to_check: Vec<PathBuf> = Vec::new();
		if let Some(exe_dir) = &exe_dir {
			dirs_to_check.push(exe_dir.join("..").join(".."));
			dirs_to_check.push(exe_dir.join(".."));
			dirs_to_check.push(exe_dir.clone());
		}
		dirs_to_check.push(std::env::current_dir().unwrap_or_default());

		for base in &dirs_to_check {
			for name in CANDIDATES {
				let path = base.join(name);
				if path.is_dir() {
					return Ok(path);
				}
			}
		}

		anyhow::bail!(
			"Tidak dapat menemukan direktori root Vinbox (win_vinbox, lin_vinbox, mac_vinbox, vinboxOS)"
		)
	}

	pub fn root(&self) -> &Path {
		&self.root
	}

	pub fn virtual_to_real(&self, virtual_path: &str) -> Result<PathBuf> {
		let trimmed = virtual_path.trim_start_matches('/');

		if trimmed.is_empty() {
			return Ok(self.root.clone());
		}

		let parts: Vec<&str> = trimmed.split('/').filter(|s| !s.is_empty()).collect();

		if parts.is_empty() {
			return Ok(self.root.clone());
		}

		let first = parts[0];
		let (real_first, rest) = match first {
			"User PC" => (USER_PC_REAL, &parts[1..]),
			"System" => (SYSTEM_REAL, &parts[1..]),
			_ => anyhow::bail!("Root virtual tidak valid: {first}"),
		};

		let mut path = self.root.join(real_first);
		for part in rest {
			path = path.join(part);
		}

		Ok(path)
	}

	pub fn real_to_virtual(&self, real_path: &Path) -> Result<String> {
		let canonical = real_path.canonicalize().unwrap_or_else(|_| real_path.to_path_buf());
		let root = self.root.canonicalize().unwrap_or_else(|_| self.root.clone());

		let relative = canonical
			.strip_prefix(&root)
			.with_context(|| format!("Path di luar root Vinbox: {}", real_path.display()))?;

		let mut parts: Vec<&str> = relative.iter().filter_map(|s| s.to_str()).collect();
		if parts.is_empty() {
			return Ok("/".to_string());
		}

		let first = parts[0];
		let virtual_root = match first {
			USER_PC_REAL => USER_PC_VIRTUAL,
			SYSTEM_REAL => SYSTEM_VIRTUAL,
			_ => anyhow::bail!("Path di luar root virtual yang dikenal: {}", real_path.display()),
		};

		parts[0] = virtual_root.trim_start_matches('/');
		Ok(format!("/{}", parts.join("/")))
	}

	pub async fn list_entries(&self, virtual_path: &str) -> Result<Vec<EntryInfo>> {
		let real_path = self.virtual_to_real(virtual_path)?;

		if !real_path.is_dir() {
			anyhow::bail!("Bukan direktori: {virtual_path}");
		}

		let mut entries = Vec::new();
		let mut read_dir = tokio::fs::read_dir(&real_path).await
			.with_context(|| format!("Gagal membaca direktori: {virtual_path}"))?;

		while let Some(entry) = read_dir.next_entry().await
			.with_context(|| format!("Gagal iterasi direktori: {virtual_path}"))?
		{
			let file_name = entry.file_name();
			let name = file_name.to_string_lossy().to_string();
			let kind = if entry.file_type().await?.is_dir() {
				EntryKind::Directory
			} else {
				EntryKind::File
			};
			entries.push(EntryInfo { name, kind });
		}

		entries.sort_by(|a, b| a.name.cmp(&b.name));
		Ok(entries)
	}

	pub async fn get_entry_info(&self, virtual_path: &str) -> Result<EntryInfo> {
		let real_path = self.virtual_to_real(virtual_path)?;

		let metadata = tokio::fs::metadata(&real_path).await
			.with_context(|| format!("Gagal mendapatkan metadata: {virtual_path}"))?;

		let name = real_path
			.file_name()
			.and_then(|s| s.to_str())
			.unwrap_or("")
			.to_string();

		let kind = if metadata.is_dir() {
			EntryKind::Directory
		} else {
			EntryKind::File
		};

		Ok(EntryInfo { name, kind })
	}

	pub async fn create_entry(&self, virtual_path: &str, kind: EntryKind) -> Result<()> {
		let real_path = self.virtual_to_real(virtual_path)?;

		match kind {
			EntryKind::Directory => {
				tokio::fs::create_dir_all(&real_path).await
					.with_context(|| format!("Gagal membuat direktori: {virtual_path}"))?;
			}
			EntryKind::File => {
				if let Some(parent) = real_path.parent() {
					tokio::fs::create_dir_all(parent).await
						.with_context(|| format!("Gagal membuat direktori induk: {virtual_path}"))?;
				}
				tokio::fs::File::create(&real_path).await
					.with_context(|| format!("Gagal membuat file: {virtual_path}"))?;
			}
		}

		Ok(())
	}

	pub async fn rename_entry(&self, from: &str, to: &str) -> Result<()> {
		let from_real = self.virtual_to_real(from)?;
		let to_real = self.virtual_to_real(to)?;

		if let Some(parent) = to_real.parent() {
			tokio::fs::create_dir_all(parent).await
				.with_context(|| format!("Gagal membuat direktori induk: {to}"))?;
		}

		tokio::fs::rename(&from_real, &to_real).await
			.with_context(|| format!("Gagal mengganti nama {from} ke {to}"))?;

		Ok(())
	}

	pub async fn copy_entries(&self, from: &str, to: &str) -> Result<()> {
		let from_real = self.virtual_to_real(from)?;
		let to_real = self.virtual_to_real(to)?;

		if let Some(parent) = to_real.parent() {
			tokio::fs::create_dir_all(parent).await
				.with_context(|| format!("Gagal membuat direktori induk: {to}"))?;
		}

		let metadata = tokio::fs::metadata(&from_real).await
			.with_context(|| format!("Gagal mendapatkan metadata: {from}"))?;

		if metadata.is_dir() {
			copy_dir(&from_real, &to_real).await?;
		} else {
			tokio::fs::copy(&from_real, &to_real).await
				.with_context(|| format!("Gagal menyalin {from} ke {to}"))?;
		}

		Ok(())
	}

	pub async fn paste_entries(&self, from: &str, to: &str) -> Result<()> {
		self.copy_entries(from, to).await?;
		self.remove_entries(from).await
	}

	pub async fn remove_entries(&self, virtual_path: &str) -> Result<()> {
		let real_path = self.virtual_to_real(virtual_path)?;

		if real_path == self.root {
			anyhow::bail!("Tidak dapat menghapus direktori root Vinbox");
		}

		let metadata = tokio::fs::metadata(&real_path).await
			.with_context(|| format!("Gagal mendapatkan metadata: {virtual_path}"))?;

		if metadata.is_dir() {
			tokio::fs::remove_dir_all(&real_path).await
				.with_context(|| format!("Gagal menghapus direktori: {virtual_path}"))?;
		} else {
			tokio::fs::remove_file(&real_path).await
				.with_context(|| format!("Gagal menghapus file: {virtual_path}"))?;
		}

		Ok(())
	}

	pub async fn read_text_preview(&self, virtual_path: &str) -> Result<String> {
		let real_path = self.virtual_to_real(virtual_path)?;

		let content = tokio::fs::read_to_string(&real_path).await
			.with_context(|| format!("Gagal membaca file: {virtual_path}"))?;

		Ok(content)
	}

	pub async fn watch(&self, _virtual_path: &str) -> Result<()> {
		Ok(())
	}

	pub async fn sync(&self) -> Result<()> {
		Ok(())
	}
}

fn copy_dir<'a>(from: &'a Path, to: &'a Path) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send + 'a>> {
	Box::pin(copy_dir_inner(from, to))
}

async fn copy_dir_inner(from: &Path, to: &Path) -> Result<()> {
	tokio::fs::create_dir_all(to).await?;

	let mut read_dir = tokio::fs::read_dir(from).await?;
	while let Some(entry) = read_dir.next_entry().await? {
		let from_path = entry.path();
		let file_name = entry.file_name();
		let to_path = to.join(file_name);

		let metadata = entry.metadata().await?;
		if metadata.is_dir() {
			copy_dir(&from_path, &to_path).await?;
		} else {
			tokio::fs::copy(&from_path, &to_path).await?;
		}
	}

	Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryKind {
	File,
	Directory,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryInfo {
	pub name: String,
	pub kind: EntryKind,
}

impl Default for VinboxFs {
	fn default() -> Self {
		Self::new().expect("Direktori root Vinbox tidak ditemukan")
	}
}
