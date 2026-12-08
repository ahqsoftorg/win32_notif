use std::{ops::Deref, time::Duration};

use crate::NotifError;
use windows::{Foundation::DateTime, Globalization::Calendar};

pub type Fallible<T> = std::result::Result<T, NotifError>;

#[repr(transparent)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateAndTime(Calendar);

impl Deref for DateAndTime {
  type Target = Calendar;

  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

impl DateAndTime {
  pub fn now() -> Fallible<Self> {
    Ok(Self(Calendar::new()?))
  }

  pub fn from_duration(dur: Duration) -> Fallible<Self> {
    let datetime = Self::now()?;
    let mut ft = datetime.GetDateTime()?;

    let ticks = i64::try_from(dur.as_nanos() / 100).map_err(|_| NotifError::DurationTooLong)?;

    ft.universal_time = ft
      .universal_time
      .checked_add(ticks)
      .ok_or(NotifError::DurationTooLong)?;

    datetime.SetDateTime(ft)?;
    Ok(datetime)
  }

  pub fn datetime(&self) -> Fallible<DateTime> {
    Ok(self.GetDateTime()?)
  }
}
