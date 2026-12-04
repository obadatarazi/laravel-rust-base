# الفصل 16: الطوابير والمهام والأحداث

## ستتعلم

- لماذا ينبغي تنفيذ بعض الأعمال بعد إرسال الرد، داخل **طابور (queue)**.
- كيف تكتب مهمة (job) بـ `#[derive(Queueable)]` و`#[job]` وترسلها.
- كيف تشغّل العامل (worker)، وكيف تختبر أن المهمة وُضعت في الطابور.

## لماذا الطوابير

لا ينبغي أن ينتظر المستخدم بينما يرسل خادمك خمسين بريداً أو يعالج فيديو مرفوعاً. يخزّن **الطابور** هذا العمل كـ *مهمة*. ينتهي الطلب فوراً، ويشغّل **عامل (worker)** منفصل المهمة في الخلفية.

استخدم الطابور للأعمال البطيئة، والأعمال التي تتحدث مع خدمات أخرى، والأعمال التي يمكن إعادة محاولتها. واستخدم `task::background` في الإطار للأعمال الصغيرة التي لا يضر فقدانها إذا أُعيد تشغيل العملية.

## كتابة مهمة

من `queues.md` في الإطار، المهمة بنية مع `impl`:

```rust,laravel
// src/jobs/process_podcast.rs
use laravel::queue::{Queueable, job};

use crate::models::Podcast;

#[derive(Queueable)]
pub struct ProcessPodcast {
    pub podcast_id: i64,
}

#[job]
impl ProcessPodcast {
    async fn handle(self) -> laravel::Result<()> {
        let podcast = Podcast::find_or_fail(self.podcast_id).await?;

        // process the podcast…

        Ok(())
    }
}
```

ثلاث قواعد:

1. تُ**سلسَل (serialised)** المهام قبل أن تنتظر في الطابور. خزّن بيانات بسيطة (معرّفات ونصوصاً وأرقاماً)، لا اتصالات مفتوحة ولا مقابض ملفات.
2. يستهلك `handle` القيمة `self`. ويجوز له أن يأخذ خدمات بـ `Inject<T>` وإعدادات بـ `Section<T>`.
3. تستطيع المهمة أن تخزّن **نموذجاً** مباشرة. يخزّن Laravel المفتاح فقط ويعيد تحميل نسخة جديدة عند تشغيل المهمة. وإذا حُذف الصف في الأثناء، تُسقط المهمة دون تشغيل.

تُكتشف المهام تلقائياً: ضعها في `src/jobs/` ولا شيء تسجّله.

## الإرسال

أرسل بـ `dispatch()` على قيمة المهمة:

```rust,laravel
ProcessPodcast { podcast_id: podcast.id }.dispatch().await?;
```

تُسلسل الخيارات قبل الإرسال: اسم الطابور، والتأخير، والاتصال. يسردها `queues.md` في الإطار تحت "Connections, queues, and delays". وكن حذراً عند الإرسال داخل معاملة قاعدة بيانات: قد تعمل المهمة قبل أن تُثبَّت المعاملة. يشرح قسم "Database transactions" في الدليل هذا السلوك.

## الإعدادات

افتراضياً يخزّن المشغّل `database` المهام في جدول `jobs`. ويُحدَّد الاتصال الافتراضي بـ `QUEUE_CONNECTION`. ويُدعم Redis وAmazon SQS عبر متغيراتهما الخاصة.

يأتي ترحيل الجدول من ماكرو في الإطار، داخل ملف ترحيل:

```rust,laravel
laravel::queue::tables!();
```

## تشغيل العامل

```bash
laravel queue:work
laravel queue:work --queue=high,default
```

يشغّل `laravel dev` عاملاً بجانب الخادم أثناء التطوير. وفي الإنتاج تشغّل العمال كعمليات مستقلة، وتعيد تشغيلها بعد كل نشر حتى تحمّل الشيفرة الجديدة. يغطي قسم "Running workers in production" في الدليل مديري العمليات.

## المهام الفاشلة

المهمة التي تستمر في الفشل تُنقل إلى جدول `failed_jobs`، حيث تستطيع فحصها وإعادة محاولتها. حدّد عدد المحاولات وأوقات المهلة لكل مهمة، حتى لا تعطّل مهمة سيئة الطابور كله.

## الأحداث والمستمعون

**الحدث (event)** يعلن أن شيئاً وقع، مثل "نُشر منشور". و**المستمعون (listeners)** يتفاعلون معه. أبقِ الأحداث صغيرة وسمِّها بصيغة الماضي (`PostPublished`). اجمع الأحداث والمستمعين المرتبطين في `src/events/` و`src/listeners/`؛ ويمكن أن يُوضع المستمع نفسه في طابور حتى لا ينتظر الطلب.

## اختبار المهام

اختبر أن المهمة الصحيحة أُرسلت، دون أن تُشغَّل. يعترض `queue::fake()` المهام:

```rust,laravel
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn uploading_a_podcast_queues_processing(app: Application) {
    let queue = queue::fake();

    app.post("/podcasts").json(json!({ "title": "Episode 1" })).await.assert_redirect();

    queue.assert_pushed::<ProcessPodcast>();
    queue.assert_pushed_times::<ProcessPodcast>(1);
}
```

اختبر منطق المهمة نفسها على حدة: أنشئ صفاً بمصنع، ثم ابنِ المهمة، واستدعِ `handle`، وتحقق من النتيجة. يعرض قسم "Testing a job" في `queues.md` هذا النمط.

## جرّب بنفسك

1. اكتب مهمة `SendWelcomeEmail { user_id: i64 }` يحمّل `handle` فيها المستخدم بـ `User::find_or_fail` ويعيد `Ok(())`.
2. أرسلها من handler بعد نجاح التسجيل.
3. اكتب اختباراً يستدعي نقطة التسجيل ويتحقق من `assert_pushed::<SendWelcomeEmail>()`.

## نقطة تحقق

1. لماذا ينبغي أن تخزّن المهمة معرّفاً بدلاً من اتصال قاعدة بيانات حي؟
2. ماذا يحدث لنموذج في الطابور حُذف صفه قبل أن يشغّله العامل؟
3. ما الفرق بين المهمة والحدث؟
