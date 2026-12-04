# الفصل 11: جولة في Laravel for Rust

## ستتعلم

- ما هو Laravel for Rust، وكيف يرتبط بـ PHP Laravel وAxum وTokio.
- كيف يُنظَّم هذا المشروع، وأي مجلد مسؤول عن أي عمل.
- كيف يمر الطلب من الشبكة إلى الـ handler ثم يعود بالرد.

## ما هو Laravel for Rust

Laravel for Rust إطار عمل ويب متكامل (full-stack). وهو مبني على **Axum** (طبقة HTTP) و**Tokio** (بيئة التشغيل غير المتزامنة) اللذين تعرفتهما في الفصل 10. وفوقهما يضيف الميزات التي يعرفها مطورو PHP Laravel: التوجيه (routing)، والوسطاء (middleware)، والجلسات (sessions)، والتحقق من المدخلات (validation)، وORM، والترحيلات (migrations)، والطوابير (queues)، والبريد، وأدوات الاختبار، وأداة سطر أوامر.

إنه برنامج **تجريبي (beta)**. تقول وثائق الإطار إن الإصدارات قبل 1.0 قد تغيّر الواجهات البرمجية. يستخدم هذا الكتاب الإصدار 0.1.4 الذي يعتمد عليه هذا المشروع، ولا يعلّم إلا الواجهات الموثقة لهذا الإصدار.

قاعدة هذا الكتاب: **لا تخمّن واجهة برمجية أبداً**. عندما تشك، اقرأ أدلة Markdown التي يحملها الإطار داخل الحزمة في `~/.cargo/registry/src/.../laravel-rust-0.1.4/docs`. ودليل المساعد الذكي للمشروع يشير إلى المكان نفسه.

## مشروعك الأول

تحتاج إلى Rust 1.99 أو أحدث، وNode.js (لأدوات الواجهة الأمامية)، وGit. ثم:

```bash
laravel new my-app --rust
cd my-app
laravel dev
```

ينشئ `laravel new --rust` المشروع، وملف `.env` مع `APP_KEY` مولّد، ويثبّت الواجهة الأمامية. ويشغّل `laravel dev` الخادم، وعامل الطابور (queue worker)، وخادم Vite للواجهة الأمامية. افتح `http://127.0.0.1:8000`.

أمر CLI هو `laravel`. وهذان الأمران ستستخدمهما باستمرار:

| الأمر | الغرض |
| --- | --- |
| `laravel route:list` | يعرض كل مسار مع الـ handler والوسطاء (`-v`) |
| `laravel migrate` | يشغّل ترحيلات قاعدة البيانات التي لم تُنفَّذ بعد |

كل أمر آخر يظهر في `laravel list`.

## تنظيم المشروع

هذا المستودع هو القالب الأساسي **laravel-rust-base**. يتبع تنظيمه أعراف الإطار، ويضيف نمطاً للواجهة الخلفية مستوحى من مشروع AromaCare بلغة PHP Laravel. أهم المجلدات:

```text
src/
├── app.rs          configures the application: routes, middleware, errors, migrations
├── main.rs         starts the application
├── routes/         api.rs, web.rs, channels.rs: lists of URIs
├── http/
│   ├── handlers/   one module per resource: index, show, store, update, destroy
│   ├── requests/   validated input structs
│   ├── resources/  JSON shape of each model
│   ├── query_filter/ allow-listed filters, sorting and paging
│   ├── middleware/ admin gate, permission checks, locale
│   └── docs/       OpenAPI schemas
├── actions/        domain work: the functions handlers call
├── models/         database models, each with its factory and policy
├── events/ listeners/ jobs/ mail/   background and messaging code
├── config/         configuration structs
└── i18n/           languages
database/
├── migrations/     forward-only schema changes
lang/               en.json and ar.json translations
tests/              feature tests (HTTP level)
docs/               this project's own documentation
```

أنفع عادة على الإطلاق: **الـ handlers تبقى نحيفة، والـ actions هي التي تنجز العمل**. يقرأ الـ handler مدخلات مُنمطة، ثم يستدعي action واحدة، ويعيد رداً.

## مسار الطلب

عندما يستدعي العميل `POST /api/admin/examples` مع جسم JSON، يمر الطلب بهذه الخطوات (انظر `docs/02-request-flow.md` في المشروع):

1. **التوجيه (Routing).** يطابق `src/routes/api.rs` الـ URI. ويضيف Laravel البادئة `/api`.
2. **الوسطاء (Middleware).** تتحقق مجموعة الإدارة من مفتاح الإيقاف، ورمز الدخول (bearer token)، ومستخدم الإدارة، والصلاحية.
3. **الاستخراج (Extraction).** تُبنى معاملات الـ handler من الطلب. يتحقق `Valid<T>` من الجسم. إذا فشل التحقق لا يعمل الـ handler أبداً.
4. **الـ handler.** يستدعي action في `src/actions/`.
5. **الرد (Response).** يشكّل الـ resource البيانات، ويغلفها `api_base::created` بالغلاف JSON.
6. **الأخطاء (Errors).** أي خطأ على `/api/*` يصبح `{ "success": false, "error": ... }`.

هذا التسلسل هو قلب الإطار. كل فصل لاحق يضيف خطوة إليه.

## الإعدادات

يحتوي `.env` على القيم التي تختلف بين الأجهزة والخوادم: رابط قاعدة البيانات، وإعدادات الواجهة البرمجية، والأسرار. لا تُرفعه إلى Git أبداً. أما الإعدادات غير السرية فتعيش في `src/config/` وتُقرأ عبر مساعدات `config` في الإطار، بدلاً من نداءات `env` المتفرقة.

قاعدة البيانات الافتراضية في هذا المشروع هي SQLite:

```ini
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
```

تصف وثائق الإطار PostgreSQL وMySQL أيضاً. تبدّل بينهما بتغيير ميزة `database-*` للحزمة `laravel-rust` في `Cargo.toml`.

## جرّب بنفسك

1. شغّل `laravel new` وافتح المجلد الذي أنشأه.
2. شغّل `laravel route:list` وابحث عن المسار `/api/examples`.
3. افتح `src/app.rs` واذكر الأشياء الأربعة التي يسجّلها `configure()`.

## نقطة تحقق

1. ما المكتبتان في Rust اللتان يقوم عليهما Laravel for Rust؟
2. ما وظيفة الـ handler، وما وظيفة الـ action؟
3. أين تقرأ وثائق الإطار عندما تشك في واجهة برمجية؟
