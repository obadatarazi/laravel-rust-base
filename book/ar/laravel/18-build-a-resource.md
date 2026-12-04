# الفصل 18: بناء مورد من البداية إلى النهاية

يبني هذا الفصل ميزة حقيقية: **الفئات (categories)**، تُقدَّم للعموم عند `/api/categories` ويديرها المديرون عند `/api/admin/categories`. قائمة المراجعة الرسمية هي `docs/03-adding-a-resource.md` في المشروع. اتبعها خطوة بخطوة. كل خطوة أدناه تذكر الملف الذي تنسخه.

مورد `examples` يفعل كل شيء بالفعل. مهمتك أن تنسخه، وتعيد تسميته، وتفهم كل جزء منه.

## الخطوة 0: خطّط للمورد

اكتب الحقول قبل أن تكتب أي شيء:

| الحقل | النوع | القواعد |
| --- | --- | --- |
| `id` | عدد صحيح | تعيّنه قاعدة البيانات |
| `name` | نص | مطلوب، 255 حرفاً على الأكثر، فريد |
| `slug` | نص | يُولَّد من الاسم |
| `publish` | قيمة منطقية | الافتراضي `false` |
| `created_at`، `updated_at` | طوابع زمنية | تلقائية |

التخطيط يوفر ساعات. معظم الأخطاء في مشاريع Laravel for Rust حقل موجود في طبقة وغائب عن أخرى.

## الخطوة 1: الترحيل

```bash
laravel make:migration create_categories_table
```

عدّل الملف المُنشأ، وانسخ الأعمدة من ترحيل المثال:

```rust,laravel
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name").unique();
            table.string("slug").index();
            table.boolean("publish").default(false);
            table.timestamps();
        })
        .await
}
```

ثم شغّل `laravel migrate`.

## الخطوة 2: النموذج والمصنع

انسخ `src/models/example.rs` إلى `src/models/category.rs`. غيّر `Example` إلى `Category`، واضبط الحقول لتطابق الجدول، واحتفظ بالمصنع. ثم صدّره من `src/models/mod.rs`:

```rust,laravel
mod category;
pub use category::{Category, CategoryFactory};
```

احتفظ بالنموذج ونطاقاته وسياسته ومصنعه في ملف واحد. يعرض الفصل 14 هذا النمط.

## الخطوة 3: الفلتر

تحوّل بنية الفلتر `?search=…&sort=…&limit=…` إلى استعلام قاعدة بيانات. انسخ `src/http/query_filter/example_filter.rs` إلى `category_filter.rs` وغيّر:

- الحقول القابلة للفلترة (مثل `search`)؛
- أعمدة الترتيب المسموح بها (`id` و`name` و`created_at`)، لأن أي عمود آخر يُحذف؛
- الدالة `apply`، التي تضيف الشروط وتنتهي دائماً بـ `id` كفاصل؛
- ثابت `CATALOG` يسرد كل فلتر. يغذي الكتالوج مستند OpenAPI ونقطة `options`، فاجعله دقيقاً.

أضف الكتالوج إلى `catalogs()` في `src/http/query_filter/catalog.rs`. يفشل اختبار المشروع `documented_sort_columns_match_the_filter` إذا اختلفا.

## الخطوة 4: الطلبات

انسخ `src/http/requests/admin/example_request.rs` إلى `category_request.rs`:

- `StoreCategoryRequest`: الحقول المطلوبة بأنواع عادية، والاختيارية كـ `Option<T>`.
- `UpdateCategoryRequest`: كل حقل `Sometimes<T>`، فيحتفظ الحقل الغائب بقيمته.
- `unique` عند التحديث يستخدم `ignore = route("category")`، حتى لا تكون الفئة "مأخوذة" من قِبل نفسها.
- لكل قاعدة مفتاح ترجمة رسالةً لها.

أضف أسماء الحقول تحت `attributes` في **الملفين**: `lang/en.json` و`lang/ar.json`. وصدّر الأنواع من `src/http/requests/admin/mod.rs`.

## الخطوة 5: الموارد (Resources)

يقرر المورد أي الحقول تصل إلى العميل. انسخ مورديْ المثال:

- `src/http/resources/example_resource.rs` إلى `category_resource.rs` الخاص بالإدارة؛
- `src/http/resources/website/example_resource.rs` إلى نسخة الموقع.

الحقول التي تظهر في عرض التفاصيل فقط قيمها `Option`، وتُملأ عندما تكون المجموعة `Details`. ونسخة الموقع تعرض الفئات المنشورة فقط، باللغة التي يطلبها الطلب.

## الخطوة 6: الـ Actions

انسخ `src/actions/examples.rs` إلى `src/actions/categories.rs`، واحتفظ بالدوال التي تحتاجها فقط، وصرّح بـ `pub mod categories;` في `src/actions/mod.rs`.

الـ action دالة async عادية. فيها يحدث العمل، ولذلك يمكن اختبارها دون HTTP:

```rust,laravel
pub async fn create(input: StoreCategoryRequest) -> laravel::Result<Category> {
    create!(Category { ..input }).await
}
```

## الخطوة 7: الـ Handlers

الـ handlers نحيفة. انسخ `src/http/handlers/api/examples.rs` إلى `api/categories.rs` للموقع، و`api/admin/examples.rs` إلى `api/admin/categories.rs` للمديرين. صرّح بالوحدتين في ملفي `mod.rs` الخاصين بهما.

يقرأ الـ handler المدخلات، ويستدعي action واحدة، ويعيد الغلاف:

```rust,laravel
pub async fn store(Valid(input): Valid<StoreCategoryRequest>) -> laravel::Result<Created<CategoryResource>> {
    let category = actions::categories::create(input).await?;

    Ok(api_base::created(CategoryResource::make(&category, SerializedGroup::Details)))
}
```

تحقق من الشكل: تعيد `api_base::created` الرمز `201` مع `{ success, message, data }`. وقاعدة المشروع أن كل رد من الواجهة البرمجية يمر عبر مورد وغلاف.

## الخطوة 8: الصلاحيات

أضف متغيراً إلى `PermissionSection` في `src/constant/permission_type.rs`، وإلى `PermissionSection::ALL`:

```rust,laravel
pub enum PermissionSection {
    Example,
    Category,
}
```

الآن يحتاج المدير إلى `MANAGE_CATEGORY`، أو `PERMISSION_SHOW_CATEGORY` للقراءة، وهكذا. ويملك `SUPER_ADMIN` كل شيء تلقائياً.

## الخطوة 9: المسارات

في `src/routes/api.rs`، أضف المسارات العامة داخل `website`، ومسارات الإدارة داخل `admin::routes` مع صلاحية لكل إجراء:

```rust,laravel
// website
{
    use crate::http::handlers::api::categories;
    resource!(categories::{index, show});
}

// admin, inside the signed-in group
{
    use crate::http::handlers::api::admin::categories;
    resource!(categories)
        .middleware_for([Action::Index, Action::Show], can(Ability::Show))
        .middleware_for([Action::Store], can(Ability::Create))
        .middleware_for([Action::Update], can(Ability::Update))
        .middleware_for([Action::Destroy], can(Ability::Delete));
}
```

استورد الوحدة باسم `categories` داخل كتلة صغيرة. ولا تكتب أبداً `resource!(admin::categories)`، لأن الإطار سيعامل `admin` كمورد أب.

شغّل `laravel route:list` وتأكد أن كل مسار يظهر مع وسطائه.

## الخطوة 10: التوثيق

مستند OpenAPI **يُولَّد** من الشيفرة. لا تعدّل `docs/openapi.json` يدوياً أبداً. الخطوات:

1. انسخ `src/http/docs/schemas/example.rs` إلى `category.rs` وصف حقول JSON وحقول الطلب.
2. انسخ `src/http/handlers/api/openapi/examples.rs` إلى `categories.rs` وصرّح بالمورد وعملياته، مستخدماً الكتالوج لمعاملات الاستعلام.
3. سجّل الوحدة في `src/http/handlers/api/openapi/mod.rs`، داخل `modules()`. بدون هذا السطر لا تظهر العمليات.
4. شغّل `laravel openapi:generate`.

لا يملك الإطار تعليقات توضيحية لكل مسار. فتصريح واحد ينتج كل عملية بمعاملاتها ورموز أخطائها.

## الخطوة 11: الاختبارات

انسخ `tests/examples.rs` إلى `tests/categories.rs` واكتب على الأقل:

- اختبار قائمة عامة (المنشور فقط)؛
- اختبار مسودة (`404` على الموقع)؛
- اختبار إنشاء مع `201`؛
- اختبار `422` لمدخلات غير صالحة؛
- اختبار `403` لكل صلاحية، لمستخدم لا يملكها.

```rust,laravel
#[laravel::test]
async fn a_user_without_permission_cannot_create_a_category(app: Application) -> laravel::Result<()> {
    app.post("/api/admin/categories")
        .acting_as(&app::testing::admin_with(&[]).await?)
        .json(json!({ "name": "Books" }))
        .await
        .assert_forbidden();

    Ok(())
}
```

تأخذ `admin_with` قائمة بأسماء الصلاحيات، مثل `"PERMISSION_SHOW_CATEGORY"`، وتنشئ مديراً نشطاً يملك تلك الصلاحيات فقط. والقائمة الفارغة تعطي مديراً بلا صلاحيات. ويستخدمها `tests/admin_auth.rs` في المستودع بهذه الطريقة.

## الخطوة 12: البوابة

```bash
scripts/check.sh
```

يجب أن ينجح كل شيء. إذا كان `check.sh` أخضر، فالمورد متسق عبر المسارات والتحقق والصلاحيات والتوثيق والاختبارات.

## قائمة المراجعة

استخدم قائمة المراجعة من `docs/03-adding-a-resource.md` في المشروع. علّم كل سطر:

- الترحيل، و`laravel migrate`
- النموذج والمصنع، مع التصدير
- الفلتر و`CATALOG`، مع إضافته إلى `catalogs()`
- طلبات الإنشاء والتحديث، مصدّرة، مع الترجمات
- موارد الإدارة والموقع، مصدّرة
- وحدة الـ actions، مصرّح بها
- الـ handlers للموقع والإدارة، مصرّح بها
- متغير `PermissionSection`
- مسارات الإدارة مع صلاحية لكل إجراء
- مخططات التوثيق، والوحدة، والإدخال في `modules()`، و`laravel openapi:generate`
- ملفات اللغة: `attributes` في `en` و`ar` معاً
- اختبارات الميزات، بما فيها حالات `403`
- `scripts/check.sh` أخضر

## جرّب بنفسك

نفّذ القائمة كاملة لمورد `Tag` بحقل واحد هو `name`. هو صغير عن قصد: الغاية أن ترى كل طبقة مرة واحدة.

## نقطة تحقق

1. بأي ترتيب تعمل الطبقات لطلب `POST /api/admin/categories`؟
2. لماذا تأخذ الـ action المدخلات المتحقَّق منها بدلاً من الطلب الخام؟
3. لماذا يجب أن يُولَّد مستند OpenAPI، لا أن يُعدَّل يدوياً؟
