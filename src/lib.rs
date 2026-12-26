//! This is the root module of this library.
//!
//! To properly register the library in an existing project using godot-rust,
//! remember to add this to your root crate's `lib.rs`:
//! ```
//! extern crate godot_toml;
//! ```
//!
//! The `gdextension` `entry_symbol` of this library is `godot_toml`.
use godot::prelude::*;
use toml::Table;

#[cfg(feature = "standalone_cdylib")]
pub struct GodotTomlExtension;
#[cfg(feature = "standalone_cdylib")]
#[gdextension(entry_symbol = godot_toml)]
unsafe impl ExtensionLibrary for GodotTomlExtension {}

#[derive(Debug, GodotClass)]
#[class(base=RefCounted, init)]
/// Used to convert TOML to Dictionaries and vice versa.
pub struct AnyTomlConverter {
    base: Base<RefCounted>,
}
#[godot_api]
impl AnyTomlConverter {
    #[func]
    /// Accessible from Godot.
    ///
    /// Converts some arbitrary `GString` that abides by the TOML standard
    /// into a `Dictionary<GString, Variant>`.
    pub fn arbitrary_toml_to_dict(input: GString) -> Dictionary<GString, Variant> {
        Self::from_arbitrary_toml(&input.to_string())
            .map_or_default(TomlToGodot::toml_datatype_to_godot)
    }
    /// Converts some arbitrary `&str` that abides by the TOML standard
    /// into a `toml::Table`.
    ///
    /// # Errors
    ///
    /// If `toml::from_str` fails.
    pub fn from_arbitrary_toml(input: &str) -> Result<Table, toml::de::Error> {
        toml::from_str(input)
    }
    #[func]
    /// Accessible from Godot.
    ///
    /// Converts a `Dictionary<GString, Variant>` into a TOML `GString`.
    ///
    /// All dictionaries' keys must only be `GString`.
    ///
    /// All dictionaries' values must only be `i64`, `f64`, `GString`, `bool`,
    /// `Gd<TomlCompatDateTime>`, `VarArray`, or `Dictionary<GString, Variant>`.
    ///
    /// Invalid values will be dropped. Invalid keys will be implicitly coerced into `GString`.
    pub fn dict_to_toml_string(input: Dictionary<GString, Variant>) -> GString {
        toml::to_string(&Self::dict_to_toml_table(input)).map_or_default(|a| a.to_gstring())
    }
    #[func]
    /// Accessible from Godot.
    ///
    /// Equivalent to `dict_to_toml_string`, but "pretty-print"s it.
    pub fn dict_to_toml_string_pretty(input: Dictionary<GString, Variant>) -> GString {
        toml::to_string_pretty(&Self::dict_to_toml_table(input)).map_or_default(|a| a.to_gstring())
    }
    /// Converts a `Dictionary<GString, Variant>` into a `toml::Table`.
    ///
    /// All dictionaries' keys must only be `GString`.
    ///
    /// All dictionaries' values must only be `i64`, `f64`, `GString`, `bool`,
    /// `Gd<TomlCompatDateTime>`, `VarArray`, or `Dictionary<GString, Variant>`.
    ///
    /// Invalid values will raise a warning and be dropped.
    /// Invalid keys will be implicitly coerced into `GString`.
    pub fn dict_to_toml_table(input: Dictionary<GString, Variant>) -> Table {
        let mut tb = Table::new();
        for (key, value) in input.iter_shared() {
            match value.try_godot_datatype_to_toml() {
                Ok(value) => {
                    tb.insert(key.to_string(), value);
                }
                Err(e) => {
                    godot_warn!("try_godot_datatype_to_toml failed: {e:#}");
                }
            }
        }
        tb
    }
}

#[derive(Debug, GodotClass)]
#[class(base=Resource, init)]
/// Representation of TOML's date time format.
pub struct TomlCompatDateTime {
    base: Base<Resource>,
    #[export]
    pub date: Option<Gd<TomlCompatDate>>,
    #[export]
    pub time: Option<Gd<TomlCompatTime>>,
    #[export]
    pub offset: Option<Gd<TomlCompatOffset>>,
}
#[godot_api]
impl TomlCompatDateTime {
    #[func]
    /// Accessible from Godot.
    ///
    /// The constructor.
    ///
    /// All fields are nullable (can be `None`).
    ///
    /// In particular, pass `offset` as `None` for local time zone.
    pub fn from_date_time_offset(
        date: Option<Gd<TomlCompatDate>>,
        time: Option<Gd<TomlCompatTime>>,
        offset: Option<Gd<TomlCompatOffset>>,
    ) -> Gd<Self> {
        Gd::from_init_fn(|base| Self {
            base,
            date,
            time,
            offset,
        })
    }
}
#[derive(Debug, GodotClass)]
#[class(base=Resource, init)]
pub struct TomlCompatDate {
    base: Base<Resource>,
    #[export]
    pub year: i64,
    #[export]
    pub month: i64,
    #[export]
    pub day: i64,
}
#[godot_api]
impl TomlCompatDate {
    #[func]
    /// Accessible from Godot.
    ///
    /// The constructor.
    pub fn from_year_month_day(year: i64, month: i64, day: i64) -> Gd<Self> {
        Gd::from_init_fn(|base| Self {
            base,
            year,
            month,
            day,
        })
    }
}
#[derive(Debug, GodotClass)]
#[class(base=Resource, init)]
pub struct TomlCompatTime {
    base: Base<Resource>,
    #[export]
    pub hour: i64,
    #[export]
    pub minute: i64,
    #[export]
    pub second: i64,
    #[export]
    pub nanosecond: i64,
}
#[godot_api]
impl TomlCompatTime {
    #[func]
    /// Accessible from Godot.
    ///
    /// The constructor.
    pub fn from_h_m_s_ns(hour: i64, minute: i64, second: i64, nanosecond: i64) -> Gd<Self> {
        Gd::from_init_fn(|base| Self {
            base,
            hour,
            minute,
            second,
            nanosecond,
        })
    }
}
#[derive(Debug, GodotClass)]
#[class(base=Resource, init)]
pub struct TomlCompatOffset {
    base: Base<Resource>,
    #[export]
    pub offset: i64,
}
#[godot_api]
impl TomlCompatOffset {
    #[func]
    /// Accessible from Godot.
    ///
    /// The constructor.
    pub fn from_offset(offset: i64) -> Gd<Self> {
        Gd::from_init_fn(|base| Self { base, offset })
    }
}
pub trait TryGodotToToml {
    type Error;
    /// Converts `self` to a fallible `toml::Value`.
    ///
    /// # Errors
    ///
    /// if the conversion fails.
    fn try_godot_datatype_to_toml(self) -> Result<toml::Value, Self::Error>;
}
pub trait GodotToToml {
    /// Converts `self` to a `toml::Value`.
    fn godot_datatype_to_toml(self) -> toml::Value;
}
pub trait TryRefGodotToToml {
    type Error;
    /// Converts `&self` to a fallible `toml::Value`.
    ///
    /// # Errors
    ///
    /// if the conversion fails.
    fn try_ref_godot_datatype_to_toml(&self) -> Result<toml::Value, Self::Error>;
}
pub trait RefGodotToToml {
    /// Converts `&self` to `toml::Value`.
    fn ref_godot_datatype_to_toml(&self) -> toml::Value;
}

impl<T> TryRefGodotToToml for T
where
    T: RefGodotToToml,
{
    type Error = !;
    fn try_ref_godot_datatype_to_toml(&self) -> Result<toml::Value, Self::Error> {
        Ok(self.ref_godot_datatype_to_toml())
    }
}
impl<T> GodotToToml for T
where
    T: RefGodotToToml,
{
    fn godot_datatype_to_toml(self) -> toml::Value {
        self.ref_godot_datatype_to_toml()
    }
}
impl<T> TryGodotToToml for T
where
    T: TryRefGodotToToml,
{
    type Error = <T as TryRefGodotToToml>::Error;
    fn try_godot_datatype_to_toml(self) -> Result<toml::Value, Self::Error> {
        self.try_ref_godot_datatype_to_toml()
    }
}

impl RefGodotToToml for GString {
    fn ref_godot_datatype_to_toml(&self) -> toml::Value {
        toml::Value::String(self.to_string())
    }
}
impl RefGodotToToml for i64 {
    fn ref_godot_datatype_to_toml(&self) -> toml::Value {
        toml::Value::Integer(*self)
    }
}
impl RefGodotToToml for f64 {
    fn ref_godot_datatype_to_toml(&self) -> toml::Value {
        toml::Value::Float(*self)
    }
}
impl RefGodotToToml for bool {
    fn ref_godot_datatype_to_toml(&self) -> toml::Value {
        toml::Value::Boolean(*self)
    }
}
impl RefGodotToToml for Gd<TomlCompatDateTime> {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "it is the caller's fault if they break the invariant that year/month/day/hour/minute/second/nanosecond are out of their sensible range"
    )]
    #[expect(
        clippy::cast_sign_loss,
        reason = "it is the caller's fault if they put negative values in year/month/day/hour/minute/second/nanosecond"
    )]
    fn ref_godot_datatype_to_toml(&self) -> toml::Value {
        toml::Value::Datetime(toml::value::Datetime {
            date: self.bind().date.as_ref().map(|a| toml::value::Date {
                year: a.bind().year as u16,
                month: a.bind().month as u8,
                day: a.bind().day as u8,
            }),
            time: self.bind().time.as_ref().map(|a| toml::value::Time {
                hour: a.bind().hour as u8,
                minute: a.bind().minute as u8,
                second: match a.bind().second {
                    0 => None,
                    other => Some(other as u8),
                },
                nanosecond: match a.bind().nanosecond {
                    0 => None,
                    other => Some(other as u32),
                },
            }),
            offset: self.bind().offset.as_ref().map(|a| match a.bind().offset {
                0 => toml::value::Offset::Z,
                other => toml::value::Offset::Custom {
                    minutes: other as i16,
                },
            }),
        })
    }
}
impl RefGodotToToml for VarArray {
    fn ref_godot_datatype_to_toml(&self) -> toml::Value {
        let mut arr = toml::value::Array::with_capacity(self.len());
        for entry in self.iter_shared() {
            if let Ok(entry) = entry.try_godot_datatype_to_toml() {
                arr.push(entry);
            }
        }
        toml::Value::Array(arr)
    }
}
impl RefGodotToToml for VarDictionary {
    fn ref_godot_datatype_to_toml(&self) -> toml::Value {
        let mut tbl = toml::value::Table::with_capacity(self.len());
        for (key, value) in self.iter_shared() {
            if let Ok(value) = value.try_godot_datatype_to_toml() {
                tbl.insert(key.to_string(), value);
            }
        }
        toml::Value::Table(tbl)
    }
}
#[derive(Debug, thiserror::Error, Clone)]
pub enum VariantCastError {
    #[error("Casting AnyDictionary to VarDictionary failed")]
    CastAnyDictionaryToVarDictionaryFailed,
    #[error("Only Gd<TomlCompatTime> is supported for Gd<_> types")]
    OnlyGdTomlCompatDataTypeAllowedForGdTypes,
    #[error("Unsupported type")]
    UnsupportedType,
}
impl TryRefGodotToToml for Variant {
    type Error = VariantCastError;
    fn try_ref_godot_datatype_to_toml(&self) -> Result<toml::Value, Self::Error> {
        match self.get_type() {
            VariantType::STRING => Ok(self.to::<GString>().godot_datatype_to_toml()),
            VariantType::INT => Ok(self.to::<i64>().godot_datatype_to_toml()),
            VariantType::FLOAT => Ok(self.to::<f64>().godot_datatype_to_toml()),
            VariantType::BOOL => Ok(self.to::<bool>().godot_datatype_to_toml()),
            VariantType::OBJECT => match self.try_to::<Gd<TomlCompatDateTime>>() {
                Ok(a) => Ok(a.godot_datatype_to_toml()),
                Err(_) => Err(VariantCastError::OnlyGdTomlCompatDataTypeAllowedForGdTypes),
            },
            VariantType::ARRAY => Ok(self.to::<VarArray>().godot_datatype_to_toml()),
            VariantType::DICTIONARY => match self.try_to_relaxed::<VarDictionary>() {
                Ok(a) => Ok(a.godot_datatype_to_toml()),
                Err(_) => Err(VariantCastError::CastAnyDictionaryToVarDictionaryFailed),
            },
            _ => Err(VariantCastError::UnsupportedType),
        }
    }
}

pub trait TomlToGodot {
    type Target;
    fn toml_datatype_to_godot(self) -> Self::Target;
}
pub trait RefTomlToGodot {
    type Target;
    fn ref_toml_datatype_to_godot(&self) -> Self::Target;
}
impl<T> TomlToGodot for T
where
    T: RefTomlToGodot,
{
    type Target = <T as RefTomlToGodot>::Target;
    fn toml_datatype_to_godot(self) -> Self::Target {
        self.ref_toml_datatype_to_godot()
    }
}

impl RefTomlToGodot for String {
    type Target = GString;
    fn ref_toml_datatype_to_godot(&self) -> Self::Target {
        self.to_gstring()
    }
}
impl RefTomlToGodot for &str {
    type Target = GString;
    fn ref_toml_datatype_to_godot(&self) -> Self::Target {
        self.to_gstring()
    }
}
impl RefTomlToGodot for i64 {
    type Target = i64;
    fn ref_toml_datatype_to_godot(&self) -> Self::Target {
        *self
    }
}
impl RefTomlToGodot for f64 {
    type Target = f64;
    fn ref_toml_datatype_to_godot(&self) -> Self::Target {
        *self
    }
}
impl RefTomlToGodot for bool {
    type Target = bool;
    fn ref_toml_datatype_to_godot(&self) -> Self::Target {
        *self
    }
}
impl RefTomlToGodot for toml::value::Date {
    type Target = Gd<TomlCompatDate>;
    fn ref_toml_datatype_to_godot(&self) -> Self::Target {
        Gd::from_init_fn(|base| TomlCompatDate {
            base,
            year: i64::from(self.year),
            month: i64::from(self.month),
            day: i64::from(self.day),
        })
    }
}
impl RefTomlToGodot for toml::value::Time {
    type Target = Gd<TomlCompatTime>;
    fn ref_toml_datatype_to_godot(&self) -> Self::Target {
        Gd::from_init_fn(|base| TomlCompatTime {
            base,
            hour: i64::from(self.hour),
            minute: i64::from(self.minute),
            second: i64::from(self.second.unwrap_or_default()),
            nanosecond: i64::from(self.nanosecond.unwrap_or_default()),
        })
    }
}
impl RefTomlToGodot for toml::value::Offset {
    type Target = Gd<TomlCompatOffset>;
    fn ref_toml_datatype_to_godot(&self) -> Self::Target {
        match self {
            Self::Z => Gd::from_init_fn(|base| TomlCompatOffset { base, offset: 0 }),
            Self::Custom { minutes } => Gd::from_init_fn(|base| TomlCompatOffset {
                base,
                offset: i64::from(*minutes),
            }),
        }
    }
}
impl RefTomlToGodot for toml::value::Datetime {
    type Target = Gd<TomlCompatDateTime>;
    fn ref_toml_datatype_to_godot(&self) -> Self::Target {
        Gd::from_init_fn(|base| TomlCompatDateTime {
            base,
            date: self.date.map(|a| a.ref_toml_datatype_to_godot()),
            time: self.time.map(|a| a.ref_toml_datatype_to_godot()),
            offset: self.offset.map(|a| a.ref_toml_datatype_to_godot()),
        })
    }
}
impl RefTomlToGodot for toml::Value {
    type Target = Variant;
    fn ref_toml_datatype_to_godot(&self) -> Self::Target {
        match self {
            toml::Value::String(a) => a.ref_toml_datatype_to_godot().to_variant(),
            toml::Value::Integer(a) => a.ref_toml_datatype_to_godot().to_variant(),
            toml::Value::Float(a) => a.ref_toml_datatype_to_godot().to_variant(),
            toml::Value::Boolean(a) => a.ref_toml_datatype_to_godot().to_variant(),
            toml::Value::Datetime(a) => a.ref_toml_datatype_to_godot().to_variant(),
            toml::Value::Array(a) => a.ref_toml_datatype_to_godot().to_variant(),
            toml::Value::Table(a) => a.ref_toml_datatype_to_godot().to_variant(),
        }
    }
}
impl RefTomlToGodot for toml::value::Array {
    type Target = VarArray;
    fn ref_toml_datatype_to_godot(&self) -> Self::Target {
        let mut arr = Array::new();
        for entry in self {
            arr.push(&entry.ref_toml_datatype_to_godot());
        }
        arr
    }
}
impl RefTomlToGodot for toml::value::Table {
    type Target = Dictionary<GString, Variant>;
    fn ref_toml_datatype_to_godot(&self) -> Self::Target {
        let mut dict = Dictionary::new();
        for entry in self {
            dict.get_or_insert(entry.0, &entry.1.ref_toml_datatype_to_godot().to_variant());
        }
        dict
    }
}
