use std::time::{Duration, Instant};

pub struct TimeKeeper {
    duration: Duration,
    time: Instant,
    creation_time: Instant,
}

impl TimeKeeper {
    pub fn new(seconds: u64) -> TimeKeeper {
        let duration = Duration::new(seconds, 10);
        let i = Instant::now();
        TimeKeeper {
            duration,
            time: i,
            creation_time: i,
        }
    }

    pub fn duration_from_creation(&self) -> Duration {
        let i = self.creation_time;
        Instant::now().duration_since(i)
    }

    pub fn did_time_ended(&self) -> bool {
        Instant::now().duration_since(self.time) > self.duration
    }

    pub fn on_ended_time(&mut self, f: impl Fn()) {
        if !self.did_time_ended() { return; }

        f();

        self.reset();
    }

    pub fn eta(&self, rem: usize, total: usize) -> Duration {
        let temp = ((total - rem) as f64) / (rem as f64);
        // println!("HEHEHE {}", temp);
        Instant::now().duration_since(self.creation_time).div_f64(temp)
    }

    /// returns pretty estimated time of arrival from remaining 
    /// amount of jobs to do and total amount of jobs to do, ie. 
    /// 
    /// let total = 3;
    /// let time_keeper = TimeKeeper::new(Duration::new(5, 0));
    /// for done in 0..total {
    ///     println!("ETA: {}", time_keeper.pretty_eta(total - done, total));
    /// }
    /// println!("ETA: {}", time_keeper.pretty_eta(0, total));
    /// 
    /// prints strings: [inf, 0 s, 0 s, Done] 
    pub fn pretty_eta(&self, rem: usize, total: usize) -> String {
        if rem == 0 { return "Done".to_owned(); }
        if total < rem { return "Total amount of jobs cannot be smaller than amount of jobs not done".to_owned(); }
        if total == rem { return "inf".to_owned(); }

        let mut d = self.eta(rem, total).as_secs();
        let s = d % 60;
        d /= 60;
        let m = d % 60;
        d /= 60;
        let h = d % 24;
        d /= 24;

        if d != 0 {
            format!("{} d {} h {} m {} s", d, h, m, s)
        } else if h != 0 {
            format!("{} h {} m {} s", h, m, s)
        } else if m != 0 {
            format!("{} m {} s", m, s)
        } else {
            format!("{} s", s)
        }
    }

    pub fn reset(&mut self) {
        self.time = Instant::now();
    }

    pub fn change_time(&mut self, new_time: Duration) {
        self.duration = new_time;
    }
}
