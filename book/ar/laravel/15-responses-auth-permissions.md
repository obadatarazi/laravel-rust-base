# الفصل 15: الردود والمصادقة والصلاحيات

## ستتعلم

- أنواع الردود التي تُعيدها الـ handlers: `Json` و`Created` و`NoContent` وإعادات التوجيه وصفحات Inertia.
- كيف تصادق واجهة الإدارة برموز الدخول (bearer tokens)، وكيف تتحقق من مستخدمي الإدارة والصلاحيات.
- أي أجزاء هذه الحماية حقيقية، وأيها لم يُدقَّق بعد.

## الردود

يُعيد الـ handler أي شيء ينفّذ `IntoResponse`. وأشهرها:

```rust,laravel
use laravel::http::{Created, NoContent};
use laravel::prelude::*;

// 200 with JSON
pub async fn show(example: Example) -> Json<ExampleResource> { /* … */ todo!() }

// 201 with JSON
pub async fn store() -> Created<ExampleResource> { todo!() }

// 204, no body
pub async fn destroy() -> NoContent { NoContent }
```

| النوع المُرجَع | الحالة | يُستخدم بعد |
| --- | --- | --- |
| `Json<T>` | 200 | أي قيمة تنفّذ `Serialize` |
| `Created` | 201 | إنشاء مورد |
| `NoContent` | 204 | الحذف |
| `redirect!(…)` | 302 | إرسال نموذج |
| `inertia::render(…)` | 200 | صفحة React أو Vue أو Svelte مع خصائصها |
| `Html::raw(…)` | 200 | HTML تثق به |

الحقول المُعلَّمة بـ `#[serde(skip)]` لا تصل إلى JSON أبداً. يستخدم نموذج `User` ذلك لكلمة المرور.

في هذا المشروع لا تعيد ردود الواجهة البرمجية `Json<T>` مجرداً. بل تمر عبر `api_base::ok` أو `created` أو `paginated`، فتغلف البيانات بغلاف `{ success, message, data }`. هذه قاعدة للمشروع لا للإطار، وهي تُبقي محلل كل عميل بسيطاً.

## من يستدعي؟

هناك نوعان من المسارات:

- مسارات `web` تستخدم **جلسة (session)** وملفات تعريف الارتباط (cookies). تستخدمها النماذج وصفحات Inertia. و`Authenticated<User>` يعيد توجيه الزوار إلى صفحة الدخول.
- مسارات `api` **عديمة الحالة (stateless)**. يرسل العميل رمزاً في ترويسة.

واجهة الإدارة في هذا المشروع مسار `api`. وتصميم مصادقتها موثّق في `features/auth/README.md`:

1. يسجّل المستخدم الدخول بـ `POST /api/admin/auth/login` (البريد الإلكتروني وكلمة المرور). تُتحقق كلمة المرور من تجزئتها (hash).
2. يُنشئ الخادم **رمز وصول (access token)** عشوائياً، ويخزّن فقط **تجزئته** SHA-256 في جدول `personal_access_tokens`، ويعيد الرمز مرة واحدة.
3. كل طلب لاحق يرسل `Authorization: Bearer <token>`. يجزّئ **حارس الطلب (request guard)** قيمة الترويسة ويبحث عنها.
4. يُدوَّر **رمز التجديد (refresh token)** في كل استخدام. إعادة استخدام رمز تجديد قديم تُلغي العائلة كلها.

تخزين التجزئة فقط يعني أن قاعدة البيانات المسرّبة لا تسرّب رموزاً حية. هذا النمط الذي توصي به `authentication.md` في الإطار.

## حماية المسارات

من `src/routes/api.rs`، تُطبَّق الطبقات على مجموعة الإدارة:

```rust,laravel
resource!(examples)
    .middleware_for([Action::Index, Action::Show], can(Ability::Show))
    .middleware_for([Action::Store], can(Ability::Create))
    .middleware_for([Action::Update], can(Ability::Update))
    .middleware_for([Action::Destroy], can(Ability::Delete));
```

ثم يمر كل طلب بالفحوص التالية بالترتيب:

1. `ensure_admin_api_enabled`: مفتاح إيقاف يغلق واجهة الإدارة كلها عندما تكون `ADMIN_API_ENABLED` قيمتها false.
2. `Authenticate::via::<AdminTokens>()`: رمز bearer صالح، وإلا فالرد `401`.
3. `ensure_admin_user`: يجب أن يكون المستخدم مديراً نشطاً، وإلا فالرد `403`.
4. `ensure_permission(...)`: يجب أن يملك المستخدم الصلاحية لهذا الإجراء، وإلا فالرد `403`.

تأتي الصلاحيات من تعداد `PermissionSection` (مثل `Example`) و`Ability` (`Show` و`Create` و`Update` و`Delete`). يمنح الدور `MANAGE_EXAMPLE` كل القدرات للقسم، أو صلاحية محددة مثل `PERMISSION_CREATE_EXAMPLE`. ودور `SUPER_ADMIN` يمنح كل شيء.

## إنشاء أول مدير

لا يخزّن المشروع كلمة مرور أبداً. أنشئ أول مدير من سطر الأوامر:

```bash
laravel migrate
laravel admin:create --email you@example.com --name "Your Name"
```

ينشئ الأمر المستخدم ويمنحه الدور `SUPER_ADMIN`. اتبع مطالبات الأمر لكلمة المرور، فهو لا يخزّنها في المستودع أبداً. ينفّذ أمر `laravel install` في المشروع الخطوات نفسها بشكل موجّه.

ثم سجّل الدخول:

```bash
curl -s -X POST http://127.0.0.1:8000/api/admin/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"you@example.com","password":"<your password>"}'
```

اضبط `ADMIN_API_ENABLED=true` في `.env` أولاً. وقيمته الافتراضية `false`.

## الاختبار بصفة مستخدم

تتجاوز الاختبارات الحارس بأن تتصرف كمستخدم مباشرة:

```rust,laravel
app.get("/api/admin/examples")
    .acting_as(&app::testing::super_admin().await?)
    .await
    .assert_ok();
```

هذا هو الشكل الذي يفرضه `AGENTS.md` في المشروع.

يغطي الفصل 17 هذا. واكتب دائماً اختبار `403` واحداً لكل صلاحية، حتى يُفشل أي فحص مفقود اختباراً.

## ما الذي لم يكتمل

يقول `features/auth/README.md` في المشروع صراحة إن هذه المصادقة **حقيقية لكنها غير مدققة**. قبل الإطلاق العام تحتاج إلى:

- مراجعة أمنية لتدفقات الدخول وإعادة التعيين والرموز؛
- حدود معدل مضبوطة على حركة مرورك (يدرجها README تحت "Limits")؛
- إدارة الأسرار لـ `APP_KEY` وبيانات اعتماد البريد؛
- خطة لأجهزة 2FA المفقودة ورموز الاسترداد.

وصف تطبيقك بأنه "آمن" لمجرد استخدامه للرموز والتجزئات مبالغة. الأمان عملية مستمرة.

## جرّب بنفسك

1. اقرأ `src/http/middleware/admin_api.rs`. وابحث عن المكان الذي يُعاد فيه `403` عند غياب صلاحية.
2. أنشئ مديراً بـ `laravel admin:create`، وسجّل الدخول بـ `curl`، واستدعِ `GET /api/admin/examples` بالرمز.
3. استدعِ العنوان نفسه دون الترويسة، ودوّن رمز الحالة.

## نقطة تحقق

1. لماذا يخزّن الخادم تجزئة رمز الوصول بدلاً من الرمز نفسه؟
2. ما الفرق بين `401` و`403` في واجهة الإدارة؟
3. لماذا لا يغني مفتاح الإيقاف عن فحوص الرمز والصلاحية؟
