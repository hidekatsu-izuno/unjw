//! ProgressMonitor popup decisions and byte accounting.
use std::{
    io::{self, Read, Seek, SeekFrom},
    time::Instant,
};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressUpdate {
    Hidden,
    Show,
    Update,
    Close,
}
pub struct ProgressMonitor {
    pub minimum: i32,
    pub maximum: i32,
    pub value: i32,
    pub note: Option<String>,
    pub millis_to_decide_to_popup: i32,
    pub millis_to_popup: i32,
    started: Instant,
    visible: bool,
    canceled: bool,
}
impl ProgressMonitor {
    pub fn new(minimum: i32, maximum: i32, note: Option<String>) -> Self {
        Self {
            minimum,
            maximum,
            value: minimum,
            note,
            millis_to_decide_to_popup: 500,
            millis_to_popup: 2000,
            started: Instant::now(),
            visible: false,
            canceled: false,
        }
    }
    pub fn set_progress(&mut self, value: i32) -> ProgressUpdate {
        self.set_progress_at(value, self.started.elapsed().as_millis() as i32)
    }
    pub fn set_progress_at(&mut self, value: i32, elapsed: i32) -> ProgressUpdate {
        self.value = value;
        if value >= self.maximum {
            self.close();
            return ProgressUpdate::Close;
        }
        if self.visible {
            return ProgressUpdate::Update;
        }
        if elapsed >= self.millis_to_decide_to_popup {
            let predicted = if value > self.minimum {
                (i64::from(elapsed) * i64::from(self.maximum.wrapping_sub(self.minimum))
                    / i64::from(value.wrapping_sub(self.minimum))) as i32
            } else {
                self.millis_to_popup
            };
            if predicted >= self.millis_to_popup {
                self.visible = true;
                return ProgressUpdate::Show;
            }
        }
        ProgressUpdate::Hidden
    }
    pub fn close(&mut self) {
        self.visible = false;
    }
    pub fn cancel(&mut self) {
        self.canceled = true;
    }
    pub fn is_canceled(&self) -> bool {
        self.canceled
    }
    pub fn is_visible(&self) -> bool {
        self.visible
    }
}
pub struct ProgressMonitorInputStream<R> {
    reader: R,
    pub monitor: ProgressMonitor,
    nread: u64,
}
impl<R> ProgressMonitorInputStream<R> {
    pub fn new(reader: R, available: i32) -> Self {
        Self {
            reader,
            monitor: ProgressMonitor::new(0, available, None),
            nread: 0,
        }
    }
    pub fn bytes_transferred(&self) -> u64 {
        self.nread
    }
    pub fn close(mut self) -> R {
        self.monitor.close();
        self.reader
    }
}
impl<R: Read> Read for ProgressMonitorInputStream<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.reader.read(buf)?;
        if n > 0 {
            self.nread += n as u64;
            self.monitor.set_progress(self.nread as i32);
        } else if !buf.is_empty() {
            self.monitor.close();
        }
        if self.monitor.is_canceled() {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                format!("progress canceled after {} bytes", self.nread),
            ));
        }
        Ok(n)
    }
}
impl<R: Seek> Seek for ProgressMonitorInputStream<R> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.nread = self.reader.seek(pos)?;
        self.monitor.set_progress(self.nread as i32);
        Ok(self.nread)
    }
}
