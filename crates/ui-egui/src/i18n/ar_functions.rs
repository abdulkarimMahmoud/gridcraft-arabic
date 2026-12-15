//! Arabic help for worksheet functions (IF, SUM, AVERAGE, etc.)
//! Tables must be strictly sorted by the English key for binary search.

/// Function descriptions sorted alphabetically by the English text.
pub(super) const DESCRIPTIONS: &[(&str, &str)] = &[
    ("Adds all the numbers in the arguments.", "جمع كافة الأرقام المحددة في الوسيطات."),
    ("Adds the cells that meet a condition.", "جمع الخلايا التي تحقق شرطاً معيناً."),
    ("Arithmetic mean of the numbers.", "إرجاع المتوسط الحسابي للأرقام."),
    ("Counts the cells that meet a condition.", "حساب عدد الخلايا التي تحقق شرطاً معيناً."),
    ("Counts the numbers.", "حساب عدد الخلايا التي تحتوي على أرقام."),
    (
        "Finds a value in the first column of a table and returns the value in the same row of another column.",
        "البحث عن قيمة في العمود الأول لجدول وإرجاع قيمة من نفس الصف في عمود آخر.",
    ),
    ("Returns one value when a condition is TRUE and another when it is FALSE.", "إرجاع قيمة معينة إذا كان الشرط صحيحاً (TRUE) وقيمة أخرى إذا كان خطأ (FALSE)."),
    ("Returns the current date.", "إرجاع التاريخ الحالي."),
    ("Returns the logical value FALSE.", "إرجاع القيمة المنطقية FALSE."),
    ("Returns the logical value TRUE.", "إرجاع القيمة المنطقية TRUE."),
];

/// Argument names without brackets or index, sorted alphabetically.
pub(super) const ARGUMENTS: &[(&str, &str)] = &[
    ("col_index_num", "رقم_فهرس_العمود"),
    ("criteria", "المعيار"),
    ("logical_test", "فحص_منطقي"),
    ("lookup_value", "قيمة_البحث"),
    ("number", "رقم"),
    ("range", "النطاق"),
    ("range_lookup", "بحث_تقريبي"),
    ("sum_range", "نطاق_الجمع"),
    ("table_array", "جدول_البيانات"),
    ("value", "القيمة"),
    ("value_if_false", "قيمة_إذا_كان_خطأ"),
    ("value_if_true", "قيمة_إذا_كان_صحيحاً"),
];
