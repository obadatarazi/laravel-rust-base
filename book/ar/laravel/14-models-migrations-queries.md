# الفصل 14: النماذج والترحيلات والاستعلامات

## ستتعلم

- كيف تتحول بنية `#[model]` إلى جدول، وكيف تنشئ الترحيلات ذلك الجدول.
- كيف تقرأ الصفوف وتنشئها وتحدّثها وتحذفها باستعلامات مُنمطة.
- كيف تُنشئ المصانع (factories) بيانات الاختبار، وكيف تُعرَّف العلاقات.

## الترحيلات: المخطط تحت التحكم بالإصدارات

تعيش تغييرات المخطط في `database/migrations/` كملفات Rust. كل ملف فيه دالة `migrate` واحدة تُنفَّذ مرة واحدة لكل قاعدة بيانات. ملف الجدول النموذجي في المشروع، `database/migrations/2026_12_02_000000_create_examples_table.rs`، يُقرأ هكذا:

```rust,laravel
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("examples", |table| {
            table.id();
            table.string("title").unique();
            table.string("slug").index();
            table.text("description").nullable();
            table.boolean("publish").default(false);
            table.timestamps();
        })
        .await
}
```

حقائق أساسية:

- يبدأ اسم الملف بطابع زمني UTC، فتعمل الترحيلات بالترتيب الذي أنشأتها به. أنشئ جديدة بـ `laravel make:migration create_categories_table`.
- الترحيلات **للأمام فقط (forward-only)**. لا يوجد `down`. للتراجع اكتب ترحيلاً جديداً. حذف عمود في الإنتاج قد يتلف البيانات.
- يكتب بانٍ المخطط SQL الصحيح لكل قاعدة بيانات.
- شغّلها بـ `laravel migrate`. يسجّل كل تشغيل ما نفّذه في جدول `migrations`.
- ضع كل تغيير جدول في ملف مستقل على MySQL، لأن MySQL يُثبّت عبارات DDL ضمنياً.

## النماذج

النموذج بنية موسومة بـ `#[model]`. كل حقل فيها عمود:

```rust,laravel
use laravel::model::{model, HasMany};
use laravel::time::Timestamp;

#[model]
pub struct Example {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub publish: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub translations: HasMany<ExampleTranslation>,
}
```

قواعد من `models.md` في وثائق الإطار:

- اسم الجدول هو اسم البنية بصيغة snake case ومجموعاً: `Example` تصبح `examples`، و`Category` تصبح `categories`. يمكن تغييره بـ `#[model(table = "...")]`.
- `Option<T>` تعني عموداً يقبل `NULL`.
- `#[default]` تعلّم عموداً له قيمة افتراضية في قاعدة البيانات، فيجوز أن تحذفه عند الإنشاء وتستلم القيمة المخزّنة لاحقاً.
- `#[has_many]` و`#[belongs_to]` تعلنان العلاقات. هذه الحقول ليست أعمدة.
- المفتاح الأساسي هو `id` افتراضياً. ومفتاح `i64` تعيّنه قاعدة البيانات.
- يشتق `#[model]` السمات `Clone` و`Debug` و`Serialize`، ويولّد `query` و`find` و`create` و`update` و`delete`. لا تسمِّ حقلاً بإحدى هذه الكلمات.

يستطيع ملف النموذج أن يحتوي أيضاً على مصنعه وسياسته، في الملف نفسه. يعرض `src/models/example.rs` في المشروع النمط الكامل.

## قراءة الصفوف

```rust,laravel
use laravel::prelude::*;

use crate::models::Post;

pub async fn index() -> laravel::Result<Json<Vec<Post>>> {
    let posts = Post::query()
        .filter(Post::votes.gt(100) & Post::published_at.is_not_null())
        .order_by(Post::published_at.desc())
        .get()
        .await?;

    Ok(Json(posts))
}
```

الأعمدة المُنمطة مثل `Post::votes` تحمل نوعها في Rust، فمقارنتها بنص تفشل وقت الترجمة بدلاً من وقت التشغيل. اجمع الشروط بـ `&` (و) و`|` (أو).

قراءات شائعة:

| النداء | يُرجع |
| --- | --- |
| `Post::find(id)` | `Option<Post>` |
| `.get()` | كل الصفوف المطابقة، كـ `Vec` |
| `.count()` | عدد الصفوف المطابقة |
| `.paginate(n)` | صفحة واحدة من الصفوف، ورقم الصفحة يُقرأ من `?page=` |

اقرن ترقيم الصفحات دائماً بـ `ORDER BY` حتمي ينتهي بـ `id` كفاصل، حتى لا تتكرر الصفوف أو تُتخطى بين الصفحات.

## كتابة الصفوف

أنشئ بـ `create!`، عادةً من بنية ملء مُتحقَّق منها (الفصل 13):

```rust,laravel
use laravel::model::create;

let post = create!(Post { ..input }).await?;
```

حدّث بـ `update!`. أما `PATCH` الذي يرسل بعض الحقول فقط، فاستخدم الحقول التي وصلت:

```rust,laravel
use laravel::model::update;

update!(user { ..input }).await?;
```

للحذف استخدم عملية `delete` الخاصة بالنموذج. يعرض `models.md` في الوثائق ("Deleting models") النداء الدقيق؛ تحقق منه هناك بدلاً من التخمين.

## منشئ الاستعلامات

تُبنى النماذج على منشئ الاستعلامات، وهو يعمل أيضاً على أي جدول بلا نموذج:

```rust,laravel
use laravel::db::{self, col};

let active: u64 = db::table("users")
    .filter(col("active").eq(true))
    .count()
    .await?;
```

لمعالجة آلاف الصفوف دون تحميلها كلها، استخدم `chunk_by_id`. يُرجع صفحات من الصفوف مرتبة بمفتاح عددي صحيح، فيستطيع الحلقة تحديث الصفوف أثناء قراءتها.

## المصانع: بيانات الاختبار

ينشئ المصنع صفوفاً واقعية للاختبارات والبذر (seeding). من `src/models/example.rs`:

```rust,laravel
#[factory(Example)]
pub struct ExampleFactory;

impl ExampleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Example> {
        let title = fake.sentence();

        create!(Example {
            slug: title.slug(),
            title,
            description: fake.paragraph(),
            publish: true,
        })
    }

    pub fn draft(self) -> Self {
        self.state(|example, _| example.publish(false))
    }
}
```

ثم يستطيع الاختبار أن يقول `Example::factory().draft().create().await?`. يستخدم الفصل 17 المصانع في الاختبارات.

## العلاقات بإيجاز

`#[belongs_to]` على الابن و`#[has_many]` على الأب يربطان الصفوف. حمّلها عند الحاجة لا دائماً. يشرح `model-relationships.md` في الوثائق التحميل المتعجل (eager loading) و`with_count` وكيف تتجنب استعلامات N+1. استعلام N+1 هو استعلام واحد لكل عنصر في قائمة، وهو أكثر أخطاء الأداء شيوعاً.

## جرّب بنفسك

1. اكتب ترحيلاً ينشئ جدول `categories` فيه `name` (فريد) و`slug` وطوابع زمنية. ابدأ بـ `laravel make:migration create_categories_table`.
2. أنشئ نموذج `Category` المطابق بـ `#[model]`.
3. اكتب دالة تُرجع كل الفئات المنشورة مرتبة بالاسم.

## نقطة تحقق

1. لماذا الترحيلات للأمام فقط في Laravel for Rust؟
2. ماذا يغيّر `#[default]` في `create!`؟
3. لماذا يجب أن ينتهي كل `ORDER BY` في استعلام مرقّم الصفحات بـ `id`؟
