# الفصل 12: التوجيه والـ Handlers

## ستتعلم

- كيف تسجّل المسارات بـ `route.get` و`route.post` وما شابههما.
- كيف يستقبل الـ handler مدخلاته عبر **معاملات** مُنمطة (extractors).
- كيف يُنشئ `resource!` مسارات CRUD القياسية، وكيف تربط مساراً باسم الـ handler الخاص به.

## المسارات قائمة

ملف المسارات دالة تستقبل `Router`. في هذا المشروع يحتوي `src/routes/api.rs` على مسارات `/api`:

```rust,laravel
use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.get("/version", version::show);
    route.get("/ping", ping::show);
}
```

كل سطر يربط **طريقة** (method) و**URI** و**handler**. طرق الـ router هي `get` و`post` و`put` و`patch` و`delete` و`options`. ومسار `GET` يجيب أيضاً على `HEAD`.

يُسمح بالإغلاقات للصفحات السريعة:

```rust,laravel
route.get("/greeting", async || "Hello World");
```

التطبيقات الحقيقية توجّه المسارات إلى **handlers** في وحداتها الخاصة، وهذا يبقي ملفات المسارات قصيرة.

## الـ Handlers

الـ handler دالة `async` في `src/http/handlers/`. معاملاتها تخبر Laravel بما تحتاجه:

```rust,laravel
use laravel::prelude::*;

pub async fn show(Params(id): Params<u64>) -> String {
    format!("User {id}")
}
```

يحلل `Params<u64>` الجزء `{id}` من الـ URI إلى `u64`. إذا لم يتحلل، يحصل الطلب على `404` ولا يعمل الـ handler أبداً.

أشهر المستخرجات:

| المعامل | ما يعطيك |
| --- | --- |
| نموذج (model) مثل `Example` | الصف الذي يسمّيه معامل المسار، أو `404` |
| `Authenticated<User>` | المستخدم المسجّل دخوله، أو إعادة توجيه للزوار |
| `Valid<T>` | جسم الطلب، بعد تحققه إلى `T` (الفصل 13) |
| `Query<T>` | سلسلة الاستعلام، محللة إلى بنية فلترة |
| `Params<T>` | معاملات المسار، مُنمطة |
| `Inject<T>` | خدمة من الحاوية (container) |
| `Request` و`Session` | الطلب الخام، أو الجلسة في مسارات `web` |

قاعدتان يجب تذكرهما:

1. `Valid<T>` و`Request` يقرآن الجسم، والجسم يُقرأ مرة واحدة فقط. ضع المعامل الذي يقرأ الجسم **أخيراً**.
2. إذا فشل الـ handler في الترجمة برسالة "this function can't handle requests"، أضف `#[debug_handler]` فوقه. عندها يشير المترجم إلى المعامل الصحيح.

## معاملات المسار والنماذج

المعامل الموضوع بين أقواس معقوفة يصبح معامل handler. وعندما يكون النوع نموذجاً، يجد Laravel الصف لك:

```rust,laravel
route.get("/examples/{example}", examples::show);
```

```rust,laravel
pub async fn show(example: Example) -> Json<ExampleResource> {
    // example was loaded from the database, or the request already got a 404
    todo!()
}
```

قيّد المعامل عندما تحتاج مفتاحاً معيناً. يوجّه هذا المشروع `GET /api/examples/slug/{example:slug}` بحيث يُعثر على المثال بواسطة الـ slug. ويغطي الفصل 14 مفاتيح المسارات.

## مسارات الموارد

تحتاج معظم الموارد إلى الإجراءات السبعة نفسها: `index` و`create` و`store` و`show` و`edit` و`update` و`destroy`. يسجّلها الماكرو `resource!` في سطر واحد:

```rust,laravel
use laravel::routing::resource;

use crate::http::handlers::api::examples;

resource!(examples::{index, show});
```

هذا يسجّل `index` و`show` فقط. أما ذكر الوحدة وحدها (`resource!(examples)`) فيسجّل كل الإجراءات التي تعرّفها. اسم الوحدة هو اسم المسار، فاجعله قصيراً وبصيغة الجمع (`examples`، `categories`).

اربط الوسطاء ببعض الإجراءات فقط:

```rust,laravel
resource!(categories)
    .middleware_for([Action::Index, Action::Show], can(Ability::Show))
    .middleware_for([Action::Store], can(Ability::Create));
```

## الربط بالـ handler

الروابط المكتوبة يدوياً تنكسر عندما يتغير المسار. بدلاً من ذلك، اربط بالـ **handler**:

```rust,laravel
let url = route!(examples::show, &example)?; // http://…/api/examples/42
let response = redirect!(examples::show, &example);
```

إذا أعدت تسمية الـ handler أو حذفته، يجد المترجم كل `route!` و`redirect!` يستخدمه. هذه شبكة أمان لا تحصل عليها مع الروابط النصية.

## المجموعات والبادئات والوسطاء

اجمع المسارات التي تشترك في بادئة أو وسيط. ومجموعة الإدارة في المشروع مثال حقيقي:

```rust,laravel
route
    .prefix("/admin")
    .middleware(ensure_admin_api_enabled)
    .group(admin::routes);
```

كل ما داخل `admin::routes` يقع تحت `/api/admin` ويمر بالوسيط أولاً. يشرح الفصل 15 حماية الإدارة بالتفصيل.

استخدم `route.get("/about", …)` لصفحة بلا منطق، و`route.view` أو `route.inertia` للصفحات التي تكفيها القوالب (انظر `routing.md` في وثائق الإطار).

## فحص المسارات

المسارات هي عقد التطبيق، فافحصها كثيراً:

```bash
laravel route:list
laravel route:list -v          # with middleware
laravel route:list --path=examples
```

تقارن اختبارات المشروع `route:list` مع مستند OpenAPI، فالمسار الموجود وغير الموثّق يُفشل البناء (الفصل 19).

## جرّب بنفسك

1. أضف مساراً `GET /api/hello/{name}` يُرجع `format!("Hello, {name}")`. استخدم `Params<String>`.
2. شغّل `laravel route:list` وابحث عن مسارك.
3. اجعل الـ handler يأخذ معاملاً ثانياً من نوع `Query<T>` وراقب ما يتغير في القائمة.

## نقطة تحقق

1. ماذا يفعل `Params<u64>` عندما يحتوي الـ URI على `abc`؟
2. لماذا يجب أن يكون `Valid<T>` آخر معامل؟
3. لماذا يكون `route!(examples::show, &example)` أأمن من كتابة `/api/examples/42` يدوياً؟
