//! Port of validator.js `src/lib/isMongoId.js`.

use crate::is_hexadecimal;
use crate::js::len16;

/// Whether `s` is a MongoDB ObjectId: 24 hexadecimal characters (a `0x` or `0h` prefix
/// counts toward the 24).
///
/// ```
/// assert!(validatorjs_rs::is_mongo_id("507f1f77bcf86cd799439011"));
/// assert!(!validatorjs_rs::is_mongo_id("507f1f77bcf86cd7994390"));
/// ```
pub fn is_mongo_id(s: &str) -> bool {
    is_hexadecimal(s) && len16(s) == 24
}
