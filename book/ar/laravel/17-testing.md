# الفصل 17: اختبار تطبيقات Laravel for Rust

## ستتعلم

- كيف ترسل اختبار الميزة (feature test) طلبات HTTP حقيقية عبر تطبيقك كله.
- كيف تتحقق من رموز الحالة ومحتوى JSON وقاعدة البيانات.
- كيف تزيّف (fake) الطوابير والبريد، وتتصرف كمستخدم، وتتحكم في الزمن.

## لماذا اختبارات الميزات

تفحص اختبارات الوحدة دالة واحدة. أما **اختبارات الميزات (feature tests)** فتفحص طلباً كاملاً: التوجيه، والوسطاء، والتحقق، والـ handler، والـ action، والرد. يتيح Laravel for Rust إرسال الطلبات إلى تطبيقك داخل العملية نفسها دون فتح منفذ شبكة، فتكون الاختبارات سريعة وواقعية.

```rust,laravel
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_application_returns_a_successful_response(app: Application) {
    app.get("/").await.assert_ok();
}
```

ينفّذ `app.get("/")` خط الوسطاء والتوجيه والأخطاء كاملاً. ويتحقق `assert_ok()` من الرمز `200`.

## تنظيم الاختبارات

- اختبارات الوحدة في الملف نفسه مع الشيفرة، داخل `#[cfg(test)]` (الفصل 9).
- اختبارات الميزات في `tests/`، ملف لكل مورد: `tests/examples.rs` و`tests/admin_auth.rs`.

تعيش أدوات الاختبار في المشروع داخل `src/testing.rs`. وتبني اختباراتك التطبيق بهذه الأدوات، فتحصل على إعدادات الاختبار:

```rust,laravel
fn admin_app() -> Application {
    app::testing::configure().with_env("ADMIN_API_ENABLED", "true").create()
}
```

يغيّر `with_env` متغيراً واحداً لتطبيق اختبار واحد. ولكل اختبار تطبيقه الخاص، وقاعدة بياناته الخاصة إذا فُعّل تجديد قاعدة البيانات.

شغّل الاختبارات:

```bash
cargo test                  # everything
cargo test examples         # only tests whose names contain "examples"
```

## إرسال الطلبات

تبدو طلبات الاختبار كطلبات التطبيق:

```rust,laravel
app.get("/api/examples").await;
app.get(format!("/api/examples/{}", id)).await;
app.post("/podcasts").json(json!({ "title": "Episode 1" })).await;
```

ضع الترويسات وأرسل المدخلات في السلسلة نفسها، واستخدم `.acting_as(&user)` لتتخطى خطوة الدخول لمستخدم:

```rust,laravel
app.get("/api/admin/examples")
    .acting_as(&app::testing::super_admin().await?)
    .await
    .assert_ok();
```

## التأكيدات

اربط التأكيدات على الرد:

```rust,laravel
app.get("/api/examples")
    .await
    .assert_ok()
    .assert_json(json!({
        "success": true,
        "statusCode": 200,
        "pagination": { "page": 1, "limit": 10, "pages": 1, "totalItems": 1 },
    }))
    .assert_json_path("pagination.items.0.title", "Visible")
    .assert_json_missing_path("pagination.items.0.publish");
```

تأكيدات مفيدة:

| التأكيد | يتحقق من |
| --- | --- |
| `assert_ok()`، `assert_not_found()` | رمز الحالة |
| `assert_redirect()` | حدوث إعادة توجيه |
| `assert_json(...)` | تطابق جزء من JSON |
| `assert_json_path(path, value)` | قيمة واحدة عند مسار، مثل `data.id` |
| `assert_json_missing_path(path)` | غياب حقل، وهذا يثبت أنه مخفي |

تأكيد `assert_json_missing_path` مهم. يجب ألا تسرّب واجهة منشورة حقولاً مثل `publish` أو المعرّفات الداخلية، ولا يوجد ما يضمن ذلك غير الاختبار.

## المصانع وقاعدة البيانات

أنشئ البيانات بالمصانع (الفصل 14):

```rust,laravel
let draft = Example::factory().draft().create().await?;
let published = create!(Example::factory() { title: "Hello World", slug: "hello-world" }).await?;
```

ثم تحقق منها:

```rust,laravel
app.get(format!("/api/examples/{}", draft.id)).await.assert_not_found();

app.get("/api/examples/slug/hello-world")
    .await
    .assert_ok()
    .assert_json_path("data.title", "Hello World");
```

يُظهر الاختبار السابق القاعدة أيضاً: **يجب ألا يظهر المسودة على الموقع العام.** اختبر القاعدة، لا المسار السعيد فقط.

## تزييف الخدمات

استبدل الآثار الجانبية بنسخ مزيفة، حتى لا ترسل الاختبارات بريداً حقيقياً أو تضع مهام حقيقية في الطابور:

```rust,laravel
use laravel::queue;
use laravel::mail;

let queue = queue::fake();
let mail = mail::fake();
```

بعد الطلب تحقق مما حدث: `queue.assert_pushed::<Job>()`، أو افحص البريد الذي سجّله الزيف. أظهر الفصل 16 زيف الطابور.

## الزمن

لا تستدعِ ساعة النظام مباشرة أبداً. استخدم `laravel::now()` حتى تستطيع الاختبارات تحريك الزمن. يعرض قسم "Time travel" في `testing.md` الإطار `app.travel(...)`. اختبر انتهاء الصلاحية (رمز صالح لساعة) بتحريك الزمن، لا بالنوم.

## اختبار الأخطاء والتحقق

يتحقق اختبار `422` من أن المدخلات غير الصالحة مرفوضة وأن الرسالة صحيحة. أرسل مدخلات سيئة، ثم تحقق من الرمز ومفاتيح الأخطاء:

```rust,laravel
app.post("/api/admin/examples")
    .acting_as(&app::testing::super_admin().await?)
    .json(json!({}))
    .await
    .assert_unprocessable();
```

يسرد `testing.md` في الإطار `assert_status(code)` لأي رمز، ومساعدات مسماة مثل `assert_unprocessable()` للحالات الشائعة.

اختبر دائماً مسار الفشل لكل نقطة تضيفها. معظم الأخطاء تعيش هناك.

## بوابة الجودة

يشغّل `scripts/check.sh` في المشروع ما يشغّله CI:

```bash
scripts/check.sh
```

يفحص التنسيق (`cargo fmt`)، ويفحص الشيفرة بتحويل التحذيرات إلى أخطاء (`cargo clippy -- -D warnings`)، ويشغّل اختبارات حزمة OpenAPI، ويشغّل اختبارات التطبيق، ويتأكد أن `docs/openapi.json` محدّث. لا يُعدّ التغيير منتهياً قبل أن ينجح.

## جرّب بنفسك

1. اكتب اختبار ميزة لـ `GET /api/examples` ينشئ مثالين منشورين ومسودة واحدة، ثم يتحقق من أن `totalItems` يساوي 2.
2. اكتب اختباراً يُعيد فيه `POST` بجسم فارغ الرمز `422`.
3. شغّل `scripts/check.sh` واقرأ مخرج كل خطوة.

## نقطة تحقق

1. ماذا يغطي اختبار الميزة مما لا يغطيه اختبار الوحدة؟
2. لماذا تتحقق من غياب حقل، لا من وجود الحقول المتوقعة فقط؟
3. لماذا تستخدم `laravel::now()` بدلاً من ساعة النظام في الشيفرة التي ستختبرها الاختبارات؟
