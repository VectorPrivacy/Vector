//! SQLite on the page's thread over the Tauri web build's own OPFS pool, so either build opens
//! the other's accounts in place. OPFS's sync handles exist only in a worker (`web/pool.js`),
//! and this thread may not block on one: each database is held in memory, read whole from the
//! pool at start, and every commit's changed pages go to the worker, which writes them into the
//! database's pool file. Adapted from sqlite-wasm-vfs's relaxed-idb (MIT), with the pool worker
//! in place of IndexedDB.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ffi::{CStr, c_char};
use std::marker::PhantomData;
use std::time::Duration;

use js_sys::{Array, Reflect, Uint8Array};
use rsqlite_vfs::ffi::{
    SQLITE_BUSY, SQLITE_ERROR, SQLITE_LOCK_RESERVED, SQLITE_FCNTL_COMMIT_PHASETWO, SQLITE_FCNTL_PRAGMA, SQLITE_FCNTL_SYNC, SQLITE_IOERR,
    SQLITE_IOERR_DELETE, SQLITE_NOTFOUND, SQLITE_OK, SQLITE_OPEN_MAIN_DB, sqlite3_file, sqlite3_vfs,
};
use rsqlite_vfs::{
    MemChunksFile, OsCallback, SQLiteIoMethods, SQLiteVfs, SQLiteVfsFile, VfsAppData, VfsError, VfsFile, VfsResult,
    VfsStore, bail, check_option, check_result, register_vfs,
};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

pub const VFS_NAME: &str = "vector-web-pool";

#[wasm_bindgen(inline_js = r#"
export function pool_databases() { return globalThis.__vectorPool?.dbs ?? []; }
export function pool_write(name, size, blocks) { return globalThis.__vectorPool.call({ t: 'write', name, size, blocks }); }
export function pool_delete(name) { return globalThis.__vectorPool.call({ t: 'delete', name }); }
export function pool_rename(name, to) { return globalThis.__vectorPool.call({ t: 'rename', name, to }); }
"#)]
extern "C" {
    fn pool_databases() -> Array;
    fn pool_write(name: &str, size: f64, blocks: Array) -> js_sys::Promise;
    fn pool_delete(name: &str) -> js_sys::Promise;
    fn pool_rename(name: &str, to: &str) -> js_sys::Promise;
}

enum Commit {
    Sync(String),
    Delete(String),
    Rename(String, String, futures::channel::oneshot::Sender<Result<(), String>>),
}

enum PoolFile {
    Main(PageFile),
    /// A rollback journal the worker found, for SQLite to play back and delete.
    Journal(MemChunksFile),
    Temp(MemChunksFile),
}

#[derive(Default)]
struct PageFile {
    file_size: usize,
    block_size: usize,
    blocks: HashMap<usize, Vec<u8>>,
    dirty: HashSet<usize>,
    sync_queued: bool,
}

impl VfsFile for PageFile {
    fn read(&self, buf: &mut [u8], offset: usize) -> VfsResult<bool> {
        if self.block_size == 0 || self.file_size == 0 {
            buf.fill(0);
            return Ok(false);
        }
        let mut done = 0;
        while done < buf.len() {
            let at = offset + done;
            let page = at / self.block_size * self.block_size;
            let Some(block) = self.blocks.get(&page).filter(|_| at < self.file_size) else { break };
            let within = at - page;
            let n = (self.block_size - within).min(buf.len() - done);
            buf[done..done + n].copy_from_slice(&block[within..within + n]);
            done += n;
        }
        if done < buf.len() {
            buf[done..].fill(0);
            return Ok(false);
        }
        Ok(true)
    }

    fn write(&mut self, buf: &[u8], offset: usize) -> VfsResult<()> {
        let size = buf.len();
        let mut fill = self.file_size;
        while fill < offset {
            self.blocks.insert(fill, vec![0; size]);
            self.dirty.insert(fill);
            fill += size;
        }
        match self.blocks.get_mut(&offset) {
            Some(block) if block.len() == size => block.copy_from_slice(buf),
            _ => {
                self.blocks.insert(offset, buf.to_vec());
            }
        }
        self.dirty.insert(offset);
        self.block_size = size;
        self.file_size = self.file_size.max(offset + size);
        Ok(())
    }

    fn truncate(&mut self, size: usize) -> VfsResult<()> {
        self.file_size = size;
        Ok(())
    }

    fn flush(&mut self) -> VfsResult<()> {
        Ok(())
    }

    fn size(&self) -> VfsResult<usize> {
        Ok(self.file_size)
    }
}

impl VfsFile for PoolFile {
    fn read(&self, buf: &mut [u8], offset: usize) -> VfsResult<bool> {
        match self {
            PoolFile::Main(f) => f.read(buf, offset),
            PoolFile::Journal(f) | PoolFile::Temp(f) => f.read(buf, offset),
        }
    }
    fn write(&mut self, buf: &[u8], offset: usize) -> VfsResult<()> {
        match self {
            PoolFile::Main(f) => f.write(buf, offset),
            PoolFile::Journal(f) | PoolFile::Temp(f) => f.write(buf, offset),
        }
    }
    fn truncate(&mut self, size: usize) -> VfsResult<()> {
        match self {
            PoolFile::Main(f) => f.truncate(size),
            PoolFile::Journal(f) | PoolFile::Temp(f) => f.truncate(size),
        }
    }
    fn flush(&mut self) -> VfsResult<()> {
        match self {
            PoolFile::Main(f) => f.flush(),
            PoolFile::Journal(f) | PoolFile::Temp(f) => f.flush(),
        }
    }
    fn size(&self) -> VfsResult<usize> {
        match self {
            PoolFile::Main(f) => f.size(),
            PoolFile::Journal(f) | PoolFile::Temp(f) => f.size(),
        }
    }
}

struct Pool {
    files: RefCell<HashMap<String, PoolFile>>,
    /// The handle writing each database, so two never do at once.
    writers: RefCell<HashMap<String, usize>>,
    tx: tokio::sync::mpsc::UnboundedSender<Commit>,
}

impl Pool {
    /// The databases the worker read from the pool, cut into their pages.
    fn preload() -> HashMap<String, PoolFile> {
        let mut out = HashMap::new();
        for entry in pool_databases() {
            let Some(name) = Reflect::get(&entry, &"name".into()).ok().and_then(|n| n.as_string()) else { continue };
            let Ok(bytes) = Reflect::get(&entry, &"bytes".into()) else { continue };
            let mut bytes = Uint8Array::new(&bytes).to_vec();
            if Reflect::get(&entry, &"journal".into()).is_ok_and(|j| j.is_truthy()) {
                let mut journal = MemChunksFile::default();
                if journal.write(&bytes, 0).is_ok() {
                    out.insert(name, PoolFile::Journal(journal));
                }
                continue;
            }
            if bytes.len() < 100 {
                continue;
            }
            // A damaged header is still held, for SQLite to refuse: skipped, a new database would
            // be written over it.
            let page_size = match u16::from_be_bytes([bytes[16], bytes[17]]) {
                1 => 65536,
                n if n >= 512 && n.is_power_of_two() => n as usize,
                _ => 8192,
            };
            let file_size = bytes.len();
            // A cut short last page is read as a whole one, for SQLite to judge.
            bytes.resize(file_size.next_multiple_of(page_size), 0);
            let blocks = bytes.chunks(page_size).enumerate().map(|(i, b)| (i * page_size, b.to_vec())).collect();
            out.insert(name, PoolFile::Main(PageFile { file_size, block_size: page_size, blocks, ..Default::default() }));
        }
        out
    }

    /// This file's pages changed since its last commit, and its size, for the worker.
    fn take_changes(&self, name: &str) -> Option<(usize, Array, Vec<usize>)> {
        let writing = self.writers.borrow().contains_key(name);
        let mut files = self.files.borrow_mut();
        let PoolFile::Main(file) = files.get_mut(name)? else { return None };
        file.sync_queued = false;
        // Half a transaction: its commit asks again.
        if writing {
            return None;
        }
        let size = file.file_size;
        let mut gone = size.next_multiple_of(file.block_size.max(1));
        while file.blocks.remove(&gone).is_some() {
            gone += file.block_size;
        }
        let dirty = std::mem::take(&mut file.dirty);
        let blocks = Array::new();
        let mut taken = Vec::with_capacity(dirty.len());
        for offset in dirty.into_iter().filter(|&o| o < size) {
            taken.push(offset);
            if let Some(block) = file.blocks.get(&offset) {
                let len = block.len().min(size - offset);
                let pair = Array::new();
                pair.push(&JsValue::from(offset as f64));
                pair.push(&Uint8Array::from(&block[..len]));
                blocks.push(&pair);
            }
        }
        Some((size, blocks, taken))
    }

    /// Pages that didn't reach storage go with the next commit: one without them would leave
    /// the database half of each.
    fn give_back(&self, name: &str, taken: Vec<usize>) {
        if let Some(PoolFile::Main(file)) = self.files.borrow_mut().get_mut(name) {
            file.dirty.extend(taken);
        }
    }

    fn release_writer(&self, name: &str, file: *mut sqlite3_file) {
        let mut writers = self.writers.borrow_mut();
        if writers.get(name) == Some(&(file as usize)) {
            writers.remove(name);
        }
    }

    async fn commit_loop(&'static self, mut rx: tokio::sync::mpsc::UnboundedReceiver<Commit>) {
        while let Some(commit) = rx.recv().await {
            let done = match commit {
                Commit::Sync(name) => match self.take_changes(&name) {
                    Some((size, blocks, taken)) => {
                        let done = JsFuture::from(pool_write(&name, size as f64, blocks)).await;
                        if done.is_err() {
                            self.give_back(&name, taken);
                        }
                        done
                    }
                    None => Ok(JsValue::UNDEFINED),
                },
                Commit::Delete(name) => JsFuture::from(pool_delete(&name)).await,
                Commit::Rename(name, to, reply) => {
                    let done = JsFuture::from(pool_rename(&name, &to)).await;
                    let _ = reply.send(done.as_ref().map(|_| ()).map_err(|e| format!("{e:?}")));
                    done
                }
            };
            if let Err(e) = done {
                vector_core::log_warn!("[Web] storage write failed: {e:?}");
            }
        }
    }
}

struct PoolStore;

impl VfsStore<PoolFile, Pool> for PoolStore {
    fn add_file(vfs: *mut sqlite3_vfs, file: &str, flags: i32) -> VfsResult<()> {
        let pool = unsafe { Self::app_data(vfs) };
        let made = if flags & SQLITE_OPEN_MAIN_DB == 0 {
            PoolFile::Temp(MemChunksFile::default())
        } else {
            PoolFile::Main(PageFile::default())
        };
        pool.files.borrow_mut().insert(file.into(), made);
        Ok(())
    }

    fn contains_file(vfs: *mut sqlite3_vfs, file: &str) -> VfsResult<bool> {
        let pool = unsafe { Self::app_data(vfs) };
        Ok(pool.files.borrow().contains_key(file))
    }

    fn delete_file(vfs: *mut sqlite3_vfs, file: &str) -> VfsResult<()> {
        let pool = unsafe { Self::app_data(vfs) };
        let Some(gone) = pool.files.borrow_mut().remove(file) else {
            return Err(VfsError::new(SQLITE_IOERR_DELETE, format!("{file} not found"))); // i18n-exempt: SQLite error
        };
        if let PoolFile::Main(_) | PoolFile::Journal(_) = gone
            && pool.tx.send(Commit::Delete(file.into())).is_err()
        {
            return Err(VfsError::new(SQLITE_IOERR_DELETE, format!("{file}: storage worker gone"))); // i18n-exempt: SQLite error
        }
        Ok(())
    }

    fn with_file<F: Fn(&PoolFile) -> VfsResult<i32>>(vfs_file: &SQLiteVfsFile, f: F) -> VfsResult<i32> {
        let name = unsafe { vfs_file.name() };
        let pool = unsafe { Self::app_data(vfs_file.vfs) };
        match pool.files.borrow().get(name) {
            Some(file) => f(file),
            None => Err(VfsError::new(SQLITE_IOERR, format!("{name} not found"))), // i18n-exempt: SQLite error
        }
    }

    fn with_file_mut<F: Fn(&mut PoolFile) -> VfsResult<i32>>(vfs_file: &SQLiteVfsFile, f: F) -> VfsResult<i32> {
        let name = unsafe { vfs_file.name() };
        let pool = unsafe { Self::app_data(vfs_file.vfs) };
        match pool.files.borrow_mut().get_mut(name) {
            Some(file) => f(file),
            None => Err(VfsError::new(SQLITE_IOERR, format!("{name} not found"))), // i18n-exempt: SQLite error
        }
    }
}

struct PoolIoMethods;

impl SQLiteIoMethods for PoolIoMethods {
    type File = PoolFile;
    type AppData = Pool;
    type Store = PoolStore;

    const VERSION: ::std::os::raw::c_int = 1;

    unsafe extern "C" fn xLock(pFile: *mut sqlite3_file, level: ::std::os::raw::c_int) -> ::std::os::raw::c_int {
        if level < SQLITE_LOCK_RESERVED {
            return SQLITE_OK;
        }
        let vfs_file = unsafe { SQLiteVfsFile::from_file(pFile) };
        let pool = unsafe { Self::Store::app_data(vfs_file.vfs) };
        let mut writers = pool.writers.borrow_mut();
        match writers.get(unsafe { vfs_file.name() } as &str) {
            Some(&held) if held != pFile as usize => SQLITE_BUSY,
            _ => {
                writers.insert(unsafe { vfs_file.name() }.into(), pFile as usize);
                SQLITE_OK
            }
        }
    }

    unsafe extern "C" fn xUnlock(pFile: *mut sqlite3_file, level: ::std::os::raw::c_int) -> ::std::os::raw::c_int {
        if level < SQLITE_LOCK_RESERVED {
            let vfs_file = unsafe { SQLiteVfsFile::from_file(pFile) };
            unsafe { Self::Store::app_data(vfs_file.vfs) }.release_writer(unsafe { vfs_file.name() }, pFile);
        }
        SQLITE_OK
    }

    /// Only a live writer counts: answering yes for a dead page's would leave its journal
    /// unplayed, and the database half written.
    unsafe extern "C" fn xCheckReservedLock(pFile: *mut sqlite3_file, out: *mut ::std::os::raw::c_int) -> ::std::os::raw::c_int {
        let vfs_file = unsafe { SQLiteVfsFile::from_file(pFile) };
        let pool = unsafe { Self::Store::app_data(vfs_file.vfs) };
        let held = pool.writers.borrow().contains_key(unsafe { vfs_file.name() } as &str);
        unsafe { *out = i32::from(held) };
        SQLITE_OK
    }

    unsafe extern "C" fn xClose(pFile: *mut sqlite3_file) -> ::std::os::raw::c_int {
        let vfs_file = unsafe { SQLiteVfsFile::from_file(pFile) };
        unsafe { Self::Store::app_data(vfs_file.vfs) }.release_writer(unsafe { vfs_file.name() }, pFile);
        unsafe { Self::xCloseImpl(pFile) }
    }

    unsafe extern "C" fn xFileControl(
        pFile: *mut sqlite3_file,
        op: ::std::os::raw::c_int,
        pArg: *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int {
        let vfs_file = unsafe { SQLiteVfsFile::from_file(pFile) };
        let pool = unsafe { Self::Store::app_data(vfs_file.vfs) };
        let name = unsafe { vfs_file.name() };
        let mut files = pool.files.borrow_mut();
        let file = check_option!(files.get_mut(name));
        let PoolFile::Main(file) = file else {
            return SQLITE_NOTFOUND;
        };
        match op {
            SQLITE_FCNTL_PRAGMA => {
                let pArg = pArg as *mut *mut c_char;
                let (key, value) = unsafe { (*pArg.add(1), *pArg.add(2)) };
                bail!(key.is_null());
                bail!(value.is_null(), SQLITE_NOTFOUND);
                let key = check_result!(unsafe { CStr::from_ptr(key) }.to_str());
                let value = check_result!(unsafe { CStr::from_ptr(value) }.to_str());
                if key.eq_ignore_ascii_case("page_size") {
                    let size = check_result!(value.parse::<usize>());
                    if size == file.block_size {
                        return SQLITE_OK;
                    } else if file.block_size == 0 {
                        file.block_size = size;
                    } else {
                        return pool.store_err(VfsError::new(SQLITE_ERROR, "page_size cannot be changed".into())); // i18n-exempt: SQLite error
                    }
                }
            }
            SQLITE_FCNTL_SYNC | SQLITE_FCNTL_COMMIT_PHASETWO if !file.sync_queued => {
                if pool.tx.send(Commit::Sync(name.into())).is_err() {
                    return pool.store_err(VfsError::new(SQLITE_ERROR, format!("{name}: storage worker gone"))); // i18n-exempt: SQLite error
                }
                file.sync_queued = true;
            }
            _ => {}
        }
        SQLITE_NOTFOUND
    }
}

struct PoolVfs<C>(PhantomData<C>);

impl<C: OsCallback> SQLiteVfs<PoolIoMethods> for PoolVfs<C> {
    const VERSION: ::std::os::raw::c_int = 1;

    // One thread: a lock's holder can't let go while this one sleeps.
    fn sleep(_dur: Duration) {}

    fn random(buf: &mut [u8]) {
        C::random(buf);
    }

    fn epoch_timestamp_in_ms() -> i64 {
        C::epoch_timestamp_in_ms()
    }
}

thread_local! {
    static INSTALLED: std::cell::Cell<Option<&'static VfsAppData<Pool>>> = const { std::cell::Cell::new(None) };
}

/// Move a closed database, and any journal it has, to another name; done once storage has it.
pub async fn rename(name: &str, to: &str) -> Result<(), String> {
    let pool = INSTALLED.with(std::cell::Cell::get).ok_or("no storage pool")?; // i18n-exempt: developer error
    {
        let mut files = pool.files.borrow_mut();
        for suffix in ["", "-journal"] {
            if let Some(file) = files.remove(&format!("{name}{suffix}")) {
                files.insert(format!("{to}{suffix}"), file);
            }
        }
    }
    let (reply, done) = futures::channel::oneshot::channel();
    // Queued behind every commit already asked for.
    pool.tx.send(Commit::Rename(name.into(), to.into(), reply)).map_err(|_| "storage worker gone")?; // i18n-exempt: developer error
    done.await.map_err(|_| "storage worker gone")? // i18n-exempt: developer error
}

/// Register the pool's VFS as SQLite's default, holding what the worker read from it.
pub fn install<C: OsCallback>() -> Result<(), String> {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let pool = Pool { files: RefCell::new(Pool::preload()), writers: Default::default(), tx };
    let vfs = register_vfs::<PoolIoMethods, PoolVfs<C>>(VFS_NAME, pool, true).map_err(|e| format!("{e:?}"))?;
    let app: &'static VfsAppData<Pool> = unsafe { PoolStore::app_data(vfs) };
    INSTALLED.with(|p| p.set(Some(app)));
    // spawn-detached: the storage writer serves every account this page opens.
    wasm_bindgen_futures::spawn_local(app.commit_loop(rx));
    Ok(())
}
