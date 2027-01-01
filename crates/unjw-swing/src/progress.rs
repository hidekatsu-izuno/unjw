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
        if popup(
            value,
            elapsed,
            self.minimum,
            self.maximum,
            self.millis_to_decide_to_popup,
            self.millis_to_popup,
        ) != 0
        {
            self.visible = true;
            return ProgressUpdate::Show;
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

/// Java evaluates the two subtractions as int before widening to long.
pub fn popup(value: i32, elapsed: i32, min: i32, max: i32, decide: i32, delay: i32) -> i32 {
    if value >= max || elapsed < decide {
        return 0;
    }
    let predicted = if value > min {
        (i64::from(elapsed) * i64::from(max.wrapping_sub(min)) / i64::from(value.wrapping_sub(min)))
            as i32
    } else {
        delay
    };
    i32::from(predicted >= delay)
}

#[test]
fn popup_uses_total_duration_and_waits_for_the_decision_threshold() {
    assert_eq!(popup(20, 499, 10, 110, 500, 2000), 0);
    assert_eq!(popup(35, 500, 10, 110, 500, 2000), 1);
    assert_eq!(popup(36, 500, 10, 110, 500, 2000), 0);
    assert_eq!(popup(10, 500, 10, 110, 500, 2000), 1);
    assert_eq!(popup(110, 500, 10, 110, 500, 0), 0);
}
