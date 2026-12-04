# الملحق ب: العمل على هذا المشروع

هذا الملحق دليل ميداني لمشروع **laravel-rust-base**. اقرأه مرة واحدة قبل أول تغيير لك، ثم أبقه مفتوحاً وأنت تعمل. يغطي البنية، وسير العمل اليومي، وطريقة خطوة بخطوة لإضافة ميزة، مع مثال محلول تستطيع تنفيذه.

## 1. الصورة الكبيرة

المشروع تطبيق Laravel for Rust مع واجهة أمامية من Inertia وReact. وتتبع واجهته الخلفية نمطاً واحداً، مستعاراً من مشروع AromaCare بلغة PHP:

```text
request → route → middleware → handler → action → model
                                          ↓
                       request struct (input) · filter (lists)
                       resource (JSON out) · docs (OpenAPI) · tests
```

لكل طبقة وظيفة واحدة:

| الطبقة | المجلد | وظيفتها |
| --- | --- | --- |
| المسار (Route) | `src/routes/api.rs` | يربط الرابط والطريقة بالـ handler. يسرد الـ URIs ولا شيء آخر. |
| الوسيط (Middleware) | `src/http/middleware/` | يفحص أشياء قبل الـ handler: مفتاح الإيقاف، ورمز الدخول، والمدير، والصلاحية. |
| الطلب (Request) | `src/http/requests/admin/` | يصف المدخلات ويتحقق منها. |
| الـ Handler | `src/http/handlers/api/` | يقرأ مدخلات مُنمطة، ويستدعي action واحدة، ويعيد الرد. يبقى قصيراً. |
| الـ Action | `src/actions/` | العمل الحقيقي: الاستعلامات والقواعد والآثار الجانبية. دوال async عادية. |
| النموذج (Model) | `src/models/` | جدول كبنية Rust، ومعه مصنعه في الملف نفسه. |
| الفلتر (Filter) | `src/http/query_filter/` | يحوّل `?search=&sort=&limit=` إلى استعلام قاعدة بيانات آمن. |
| المورد (Resource) | `src/http/resources/` | يقرر أي الحقول تخرج من الواجهة، وبأي شكل. |
| الغلاف (Envelope) | `src/http/api_base/` | يغلف كل رد بالشكل `{ success, message, data }`. |
| التوثيق (Docs) | `src/http/handlers/api/openapi/` و`src/http/docs/` | يصف الواجهة لـ OpenAPI. ملف JSON يُولَّد ولا يُكتب يدوياً أبداً. |
| الاختبارات (Tests) | `tests/` | ترسل طلبات حقيقية عبر المكدس كله. |

القاعدة التي تحفظ هذا كله: **الـ handlers تبقى نحيفة، والـ actions تنجز العمل، والتوثيق المولَّد والاختبارات يتحققان من أن الطبقات متفقة.**

## 2. أين يعيش كل شيء

```text
laravel-rust-base/
├── src/
│   ├── app.rs                 configuration: routes, middleware, errors, migrations
│   ├── lib.rs                 declares every module (a file not declared here is ignored!)
│   ├── routes/                api.rs (the /api routes), web.rs, channels.rs
│   ├── http/
│   │   ├── handlers/api/      website and admin handlers, plus openapi/ (docs modules)
│   │   ├── requests/admin/    store and update input structs
│   │   ├── resources/         JSON shapes (admin and website/)
│   │   ├── query_filter/      filters, sorting, catalog.rs (list of all filters)
│   │   ├── middleware/        admin_api.rs (permission checks), locale.rs
│   │   ├── api_base/          the response envelope
│   │   └── docs/              OpenAPI schemas and shared parameters
│   ├── actions/               domain work, one file per resource
│   ├── models/                one file per model: model, factory, policy
│   ├── constant/              permission sections, roles, serialized groups
│   ├── exceptions/            error envelope
│   ├── i18n/                  languages
│   ├── console/               artisan-style commands (admin:create, install, openapi:generate)
│   └── config/                configuration structs
├── database/migrations/       forward-only schema changes
├── lang/en.json, ar.json      every API message, in both languages
├── features/                  one README per feature: what it does, how to remove it
├── docs/                      the project's own guides (read 03-adding-a-resource.md)
├── crates/api_openapi/        a small private library that builds the OpenAPI document
├── tests/                     feature tests (examples.rs, admin_auth.rs, docs.rs, ...)
└── scripts/check.sh           the release gate: formatting, linting, tests, docs check
```

مجلدان يستحقان انتباهاً خاصاً:

- **`features/`** يشرح كل مجال اختياري. إذا أردت أن تعرف كيف تعمل المصادقة، فاقرأ `features/auth/README.md` قبل الشيفرة.
- **`docs/03-adding-a-resource.md`** هو قائمة المراجعة الرسمية لكل مورد جديد. هذا الملحق يلخّصها، والأصل هو المرجع.

## 3. وثائق الإطار

يأتي Laravel for Rust بتوثيقه الخاص، المطابق للإصدار الدقيق الذي يستخدمه المشروع (0.1.4). اعثر عليه بالأمر:

```bash
cargo metadata --format-version 1 --offline \
  | python3 -c "import json,sys; [print(p['manifest_path'].rsplit('/',1)[0]+'/docs') for p in json.load(sys.stdin)['packages'] if p['name']=='laravel-rust']"
```

افتح `documentation.md` في ذلك المجلد لترى فهرس المحتويات. ابحث عن الواجهة هناك قبل أن تستخدمها. ولا تخمّن واجهة إطار من PHP Laravel أو من إطار Rust آخر أبداً.

## 4. سير العمل اليومي

اتبع هذه الحلقة في كل تغيير:

1. **اسحب آخر الشيفرة** وتحقق من الفرع: `git status` ثم `git pull`.
2. **شغّل التطبيق**: `laravel dev`. يشغّل الخادم وعامل الطابور والواجهة الأمامية. افتح `http://127.0.0.1:8000`.
3. **اقرأ قبل أن تكتب**: ابحث عن ملف مشابه (مثل `examples`) وانسخ نمطه.
4. **غيّر شيئاً واحداً في كل مرة.** الخطوات الصغيرة تجعل الأخطاء سهلة الإيجاد.
5. **شغّل الفحوص السريعة** أثناء عملك: `cargo test <name>` يشغّل الاختبارات التي يطابق اسمها فقط.
6. **شغّل البوابة** قبل أن تنتهي: `scripts/check.sh`. يجب أن ينتهي بـ `All checks passed.`
7. **أعد توليد التوثيق** عندما تغيّر واجهة برمجية: `laravel openapi:generate`، ثم راجع الفرق في `docs/openapi.json`.
8. **اسأل قبل الإيداع (commit) أو الدفع (push).** لا تودع ولا تدفع إلا عندما يطلب المالك ذلك.

### الأوامر التي ستستخدمها

تتبع الأوامر في هذا الكتاب لوحة الألوان من المقدمة: اسم الأمر أزرق مخضر، وكلمة الفعل لها لونها الخاص، والأسماء التي تختارها برتقالية.

```bash
laravel new my-app --rust         # create a project
laravel dev                       # run server, worker and frontend
laravel route:list -v             # list routes with their middleware
laravel make:migration create_tags_table
laravel migrate                   # apply new migrations
laravel openapi:generate          # rebuild docs/openapi.json
laravel admin:create --email you@example.com --name "Your Name"
cargo test tags                   # run tests whose name contains "tags"
cargo fmt                         # format Rust code
cargo clippy --all-targets        # lint Rust code
scripts/check.sh                  # the full gate
```

## 5. كيف تضيف ميزة جديدة

استخدم هذا الترتيب في كل مرة. يصلح لمورد جديد، أو حقل جديد، أو نقطة نهاية جديدة.

| الخطوة | السؤال الذي تجيب عنه | أين |
| --- | --- | --- |
| 1 | ما البيانات التي تُخزَّن؟ | خطط للجدول: الأسماء والأنواع، والمطلوب، والفريد |
| 2 | ماذا يرسل المستخدمون ويستقبلون؟ | خطط للطلب وحقول المورد |
| 3 | أي صلاحية تتحكم فيها؟ | `src/constant/permission_type.rs` |
| 4 | هل توجد ميزة مشابهة لأنسخها؟ | `examples` هو المورد المرجعي |
| 5 | هل هي إجراء CRUD قياسي؟ | إذا لم تكن كذلك، فأنشئ وحدة مورد فرعي، ولا تضف فعلاً مخصصاً إلى handler موجود |
| 6 | هل يصف اختبار القاعدة؟ | اكتب الاختبار قبل الكود أو معه |
| 7 | هل يتطابق التوثيق؟ | `docs/openapi.json` عبر المولّد |
| 8 | هل تمر البوابة؟ | `scripts/check.sh` |

## 6. جرّب بنفسك: أضف مورد `Tag`

هذا المثال يضيف مورداً صغيراً اسمه **Tags** بحقل واحد هو `name`. يلمس كل طبقة مرة واحدة. نفّذه بالترتيب.

**الخطوة 1. أنشئ الترحيل.**

```bash
laravel make:migration create_tags_table
```

افتح الملف الجديد في `database/migrations/` واكتب:

```rust,laravel
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("name").unique();
            table.timestamps();
        })
        .await
}
```

شغّل `laravel migrate`.

**الخطوة 2. أنشئ النموذج.** أنشئ `src/models/tag.rs` وانسخ شكل `src/models/example.rs`:

```rust,laravel
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

صدّره في `src/models/mod.rs` بـ `mod tag;` و`pub use tag::Tag;`.

**الخطوة 3. أنشئ الطلب.** أنشئ `src/http/requests/admin/tag_request.rs`:

```rust,laravel
use laravel::prelude::*;

use crate::models::Tag;

#[laravel::input(fills = Tag)]
#[validate(anyone)]
pub struct StoreTagRequest {
    #[validate(required, max_length(100), unique(Tag::name))]
    pub name: String,
}
```

صدّره من `src/http/requests/admin/mod.rs`.

**الخطوة 4. أنشئ الـ action.** أنشئ `src/actions/tags.rs`:

```rust,laravel
use laravel::model::create;
use laravel::prelude::*;

use crate::http::requests::admin::StoreTagRequest;
use crate::models::Tag;

pub async fn store(input: StoreTagRequest) -> laravel::Result<Tag> {
    create!(Tag { ..input }).await
}
```

صرّح بـ `pub mod tags;` في `src/actions/mod.rs`.

**الخطوة 5. أنشئ الـ handler.** أنشئ `src/http/handlers/api/admin/tags.rs`، وصرّح به في `src/http/handlers/api/admin/mod.rs`:

```rust,laravel
use laravel::http::Created;
use laravel::prelude::*;

use crate::actions;
use crate::http::requests::admin::StoreTagRequest;
use crate::models::Tag;

pub async fn store(Valid(input): Valid<StoreTagRequest>) -> laravel::Result<Created<Tag>> {
    let tag = actions::tags::store(input).await?;

    Ok(Created(tag))
}
```

قاعدة المشروع أن كل رد يمر عبر غلاف ومورد. ونوع الرد `Created` يأتي من `responses.md` في الإطار ("Created and no content")؛ تحقق من شكله الدقيق هناك. في النسخة الأولى يكفي إعادة النموذج لتتعلم التدفق. وقبل إصدار المشروع أضف `TagResource` في `src/http/resources/`، كما يُظهر `example_resource.rs`.

**الخطوة 6. أضف المسار.** في `src/routes/api.rs`، داخل مجموعة الإدارة، أضف المسار بجانب موارد الإدارة الأخرى. احتفظ بالصلاحيات على كل إجراء كما يفعل الكود الموجود. ثم تحقق:

```bash
laravel route:list --path=tags
```

**الخطوة 7. اكتب الاختبار.** أنشئ `tests/tags.rs`:

```rust,laravel
use app::models::Tag;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_admin_can_create_a_tag(app: Application) -> laravel::Result<()> {
    app.post("/api/admin/tags")
        .acting_as(&app::testing::super_admin().await?)
        .json(json!({ "name": "rust" }))
        .await
        .assert_created();

    Ok(())
}

#[laravel::test]
async fn a_tag_name_is_required(app: Application) -> laravel::Result<()> {
    app.post("/api/admin/tags")
        .acting_as(&app::testing::super_admin().await?)
        .json(json!({}))
        .await
        .assert_unprocessable();

    Ok(())
}
```

شغّله:

```bash
cargo test tags
```

إذا فشل اختبار، اقرأ الرسالة. تذكر الرمز الذي حصلت عليه والرمز الذي كنت تتوقعه.

**الخطوة 8. شغّل البوابة.** عندما تنجح الاختبارات:

```bash
scripts/check.sh
```

مسار إدارة جديد بلا توثيق OpenAPI يجعل اختبارات التوثيق تفشل. وهذه شبكة الأمان وهي تعمل. أكمل التوثيق في `src/http/handlers/api/openapi/` (انسخ `examples.rs`)، وسجّل الوحدة في `modules()`، ثم شغّل `laravel openapi:generate` والفحص مرة أخرى.

## 7. جرّب بنفسك: أضف حقلاً إلى مورد موجود

إضافة حقل هي التغيير الأكثر شيوعاً. يضيف هذا المثال حقل `subtitle` إلى `examples`.

1. **الترحيل**: `laravel make:migration add_subtitle_to_examples_table`. اكتب ترحيلاً جديداً يضيف العمود. لا تعدّل ترحيلاً قديماً سبق تنفيذه أبداً؛ فقاعدة الإطار أنه للأمام فقط.
2. **النموذج**: أضف `pub subtitle: Option<String>,` إلى `src/models/example.rs`. الحقول الاختيارية تكون `Option`.
3. **الطلب**: أضف الحقل إلى `StoreExampleRequest` و`UpdateExampleRequest` في `src/http/requests/admin/example_request.rs`، مع قواعد إن لزم.
4. **المورد**: أضفه إلى موارد الإدارة والموقع، `src/http/resources/example_resource.rs` و`website/example_resource.rs`.
5. **اللغة**: أضف اسم الحقل تحت `attributes` في `lang/en.json` و`lang/ar.json`.
6. **الاختبار**: أضف تأكيداً في `tests/examples.rs` بأن الحقل يُعاد.
7. **التوثيق**: أضف الخاصية إلى المخطط في `src/http/docs/schemas/example.rs`، ثم شغّل `laravel openapi:generate`.
8. **البوابة**: `scripts/check.sh`.

## 8. أخطاء شائعة وكيف تصلحها

| العَرَض | السبب المحتمل | الإصلاح |
| --- | --- | --- |
| ملفك يُتجاهل؛ ولا يحدث شيء | الوحدة غير مصرّح بها في `mod.rs` أو `lib.rs` الأب | أضف `pub mod` أو `mod` |
| "this function can't handle requests" | معامل قراءة الجسم ليس الأخير | انقل `Valid<T>` إلى الآخر، أو أضف `#[debug_handler]` |
| `route:list` لا يعرض مسارك | أُضيف المسار خارج المجموعة المسجلة | افحص `src/routes/api.rs` |
| يفشل اختبار التوثيق بعد مسار جديد | المسار بلا وحدة OpenAPI | سجّله في `modules()`، ثم أعد التوليد |
| 422 برسالة غير متوقعة | مفتاح الترجمة مفقود | أضفه إلى `lang/en.json` و`lang/ar.json` معاً |
| المدير يحصل على 403 | الصلاحية مفقودة | امنح الدور `MANAGE_<SECTION>` أو الصلاحية المحددة |
| يفشل `scripts/check.sh` في `fmt` | التنسيق | شغّل `cargo fmt` ثم افحص مرة أخرى |
| الاختبارات تمر لكن التطبيق يتصرف بشكل مختلف | الاختبار استخدم زيفاً أو حالة مصنع تختلف عن الإنتاج | اقرأ إعداد الاختبار وبيانات البذر |

## 9. قائمة المراجعة قبل أن تقول "تم"

- [ ] التغيير يتبع نمطاً موجوداً، من `examples` أو من التوثيق.
- [ ] كل وحدة جديدة مصرّح بها.
- [ ] لكل إجراء إدارة صلاحية واختبار `403`.
- [ ] كل حقل جديد في ملفي اللغة معاً.
- [ ] تم تشغيل `laravel openapi:generate`، وتمت مراجعة الفرق.
- [ ] ينتهي `scripts/check.sh` بـ `All checks passed.`
- [ ] سألت المالك قبل الإيداع أو الدفع.

## 10. إلى أين تذهب بعد ذلك

- اقرأ `features/auth/README.md` قبل أن تلمس تسجيل الدخول أو الرموز أو الصلاحيات. هذه المجالات حقيقية لكنها غير مدققة.
- اقرأ `docs/07-conventions.md` لقواعد التسمية.
- اقرأ `docs/08-testing.md` لمعرفة كيف تُنظم الاختبارات.
- اقرأ `documentation.md` في وثائق الإطار عندما تكون واجهة غير واضحة.
