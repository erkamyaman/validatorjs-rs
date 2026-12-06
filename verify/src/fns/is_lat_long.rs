use crate::*;

/// `isLatLong`.
pub fn is_lat_long(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let o = Opts::from_arg(&options);
    let options = validatorjs_rs::LatLongOptions {
        check_dms: o.flag("checkDMS", false),
    };
    Ok(validatorjs_rs::is_lat_long(&s, &options))
}
