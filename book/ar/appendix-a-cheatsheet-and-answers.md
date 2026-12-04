# الملحق أ: ورقة مرجعية سريعة، والقاموس، وإجابات نقاط التحقق

## ورقة مرجعية لـ Rust

```rust,snippet
let x = 5;                    // immutable
let mut y = 0;                // mutable
const MAX: u32 = 100;         // compile-time constant
let t: (i32, &str) = (1, "a");
let a: [i32; 3] = [1, 2, 3];

fn add(a: i32, b: i32) -> i32 { a + b }      // last expression is returned

let s2 = s1;                  // move (s1 is no longer valid for String)
let s3 = s1.clone();          // deep copy
fn read(s: &String) {}        // shared borrow: many allowed
fn write(s: &mut String) {}   // exclusive borrow: one at a time

struct P { x: i32 }          // #[derive(Debug)] to print with {:?}
impl P { fn new() -> Self { Self { x: 0 } } fn get(&self) -> i32 { self.x } }

enum Shape { Circle(f64), Dot }
match shape { Shape::Circle(r) => r, Shape::Dot => 0.0 }   // must be exhaustive
if let Some(v) = maybe { }

fn parse(s: &str) -> Result<i32, ParseIntError> { let n = s.parse::<i32>()?; Ok(n) }
let v: Option<i32> = None; v.unwrap_or(0);

let v: Vec<i32> = vec![1, 2, 3];
let total: i32 = v.iter().filter(|x| **x > 1).map(|x| x * 2).sum();
let m: HashMap<String, u32> = HashMap::new();
*m.entry(key).or_insert(0) += 1;

trait Greet { fn hi(&self) -> String; }
fn show<T: Display>(t: T) {}  fn show2(t: &impl Greet) {}
let items: Vec<Box<dyn Greet>> = vec![];

let f = |x: i32| x + 1;       let g = move || println!("{name}");

std::thread::spawn(move || { });   // join with handle.join()
Arc::new(Mutex::new(0));           // shared mutable across threads

#[cfg(test)] mod tests { #[test] fn works() { assert_eq!(1 + 1, 2); } }
```

## ورقة مرجعية لـ Laravel for Rust

```bash
laravel new app --rust        # create a project
laravel dev                   # server + worker + frontend
laravel route:list -v         # routes with middleware
laravel make:migration create_things_table
laravel migrate
laravel admin:create --email you@example.com --name "Name"
laravel queue:work
laravel openapi:generate      # never edit docs/openapi.json by hand
scripts/check.sh              # the release gate
cargo test things             # tests whose name matches
```

```rust,laravel
route.get("/things/{thing}", things::show);      // model binding by URI segment
resource!(things::{index, show});                // selected actions only
route!(things::show, &thing)?;                   // link by handler

#[laravel::input(fills = Thing)]
#[validate(anyone)]
pub struct StoreThing { #[validate(required, max_length(255))] name: String }

pub async fn store(Valid(input): Valid<StoreThing>) -> laravel::Result<Created<ThingResource>>

let rows = Thing::query().filter(Thing::publish.eq(true)).get().await?;
create!(Thing { ..input }).await?;
update!(thing { ..input }).await?;

#[laravel::test]
async fn name(app: Application) -> laravel::Result<()> {
    app.get("/api/things").await.assert_ok();
    Ok(())
}
```

## القاموس

| English | المعنى |
| --- | --- |
| Borrow (`&`, `&mut`) | مرجع مؤقت إلى قيمة يملكها غيرك |
| Cargo | أداة البناء وإدارة الحزم في Rust |
| Closure | دالة بلا اسم تستطيع التقاط المتغيرات |
| Crate | وحدة ترجمة في Rust: ملف تنفيذي أو مكتبة |
| Drop | تحرير القيمة عندما يخرج مالكها من نطاقه |
| Enum | نوع يكون واحداً من عدة متغيرات، ويجوز أن يحمل كل متغير بيانات |
| Extractor | معامل في الـ handler يبنيه Laravel من الطلب |
| Factory | شيفرة تنشئ صفوف اختبار واقعية |
| Feature test | اختبار يرسل طلباً حقيقياً عبر التطبيق كله |
| Fill struct | بنية مدخلات تحفظ مباشرة في نموذج |
| Generic | نوع أو دالة معلّمة بأنواع أخرى |
| Iterator | تسلسل كسول من القيم يُعالج خطوة بخطوة |
| Lifetime | مدة الكود التي يكون فيها المرجع صالحاً |
| Migration | تغيير مرقّم للمخطط في قاعدة البيانات، للأمام فقط |
| Move | نقل الملكية إلى ربط آخر |
| Option | قيمة قد تكون `Some` أو `None` |
| Ownership | القاعدة التي تقول إن لكل قيمة مالكاً واحداً، وهو الذي يحررها |
| Queue | قائمة مهام في الخلفية تنتظر عاملاً |
| Result | قيمة هي `Ok` عند النجاح أو `Err` عند الفشل |
| Slice | عرض مستعار لجزء من مجموعة، مثل `&str` |
| Trait | مجموعة من الدوال يستطيع النوع تطبيقها، مثل الواجهة (interface) |
| Validation | فحص المدخلات مقابل القواعد قبل أن يعمل الـ handler |

## إجابات نقاط التحقق

**الفصل 1.** 1. يبني `cargo run` المشروع بإعداداته وتبعياته ثم يشغّله، أما `rustc` فيترجم ملفاً واحداً فقط. 2. يستخدم `{}` الصيغة المعروضة للنص المقروء، و`{:?}` صيغة Debug التي تُظهر البنية. 3. `main` نقطة الدخول التي يستدعيها نظام التشغيل.

**الفصل 2.** 1. يمنع التغييرات العرضية، وهي مصدر شائع للأخطاء. 2. يُنشئ الـ shadowing متغيراً جديداً ويجوز أن يغيّر نوعه، أما `mut` فيغيّر قيمة المتغير نفسه. 3. تُرجع الدالة `()` ويُبلغ المترجم عن عدم تطابق النوع.

**الفصل 3.** 1. لكل قيمة مالك واحد؛ ونهاية نطاق المالك تحرر القيمة؛ ويمكن نقل الملكية. 2. الأعداد الصحيحة من نوع `Copy`، فإسنادها ينسخ البتات. أما `String` فتملك ذاكرة الكومة، فإسنادها ينقل الملكية. 3. السماح بالاثنين معاً يسمح لقارئ أن يرى البيانات تتغير من تحته، وهذا يسبب أخطاء وسباقات بيانات.

**الفصل 4.** 1. الطريقة (method) تأخذ `self`؛ أما الدالة المرتبطة (associated function) فلا تأخذه وتُستدعى بـ `::`. 2. حتى يُعالج كل احتمال، ولا يُنسى متغير جديد. 3. عندما تهتم بمتغير واحد فقط وتريد شيفرة أقصر.

**الفصل 5.** 1. يستطيع `null` أن يُستخدم بالخطأ؛ أما `Option` فيُجبر البرنامج على معالجة الغياب. 2. يُعيد `Err` من الدالة الحالية. 3. في الاختبارات والأمثلة، أو عندما يكون الفشل خطأً في البرنامج لا يمكن التعافي منه؛ لا في معالجة الطلبات.

**الفصل 6.** 1. يمنحك `get` خياراً؛ أما `[]` فيفترض أن الفهرس موجود. 2. `String` مملوك وقابل للنمو؛ و`&str` مستعار. ومعاملات الدوال يجب أن تكون عادةً `&str`. 3. يجد الإدخال الخاص بـ `word`، ويضيف `0` إذا كان غائباً، ثم يزيد عدّاده بواحد.

**الفصل 7.** 1. السمة تصف السلوك؛ والمعامل العام (generic) مكان محجوز لنوع. 2. يخبر المترجم أن `T` يمكن طباعته بـ `{}`. 3. عندما تحتاج أنواعاً مختلفة في مجموعة واحدة، بتكلفة صغيرة وقت التشغيل.

**الفصل 8.** 1. لا يعمل شيء حتى يطلب مستهلك القيم. 2. المحوِّلات تُرجع مُكرِّرات جديدة؛ والمستهلكات تنتج قيمة نهائية. 3. لأن `filter` يستلم مرجعاً لكل عنصر، فتحتاج إلى إزالة مرجع أو مرجعين لمقارنته.

**الفصل 9.** 1. لا يستطيع المترجم أن يعرف من أي مدخل تستعير النتيجة، و`'a` يقول إن النتيجة لا تعيش أطول من المدخلات. 2. عندما يتشارك عدة مالكين قيمة في خيط واحد؛ أما `Box` فله مالك واحد. 3. يجعل `pub` العنصر مرئياً خارج وحدته؛ والعناصر الخاصة مخفية.

**الفصل 10.** 1. بدون `move` قد يعيش الـ thread أطول من المتغير المستعار. 2. يستخدم `Arc` عداً ذرياً وهو آمن عبر الـ threads؛ أما `Rc` فليس كذلك. 3. الحجب يوقف كل المهام الأخرى على ذلك الـ thread.

**الفصل 11.** 1. Axum وTokio. 2. الـ handler يعالج تبادل HTTP؛ والـ action تنجز عمل المجال. 3. وثائق Markdown التي يحملها الإطار للإصدار الدقيق.

**الفصل 12.** 1. يُرجع `404` ولا يعمل الـ handler. 2. لأنه يقرأ الجسم، والجسم يُقرأ مرة واحدة فقط. 3. إذا تغيّر الـ URI، يجد المترجم الروابط المكسورة؛ أما الروابط النصية فتفشل بصمت.

**الفصل 13.** 1. حتى يكون لكل طلب قاعدة واضحة تحدد من يحق له الإرسال. 2. طلب الإنشاء يحتاج حقوله المطلوبة؛ وطلب التحديث يستخدم `Sometimes<T>` فتحتفظ الحقول الغائبة بقيمها. 3. نوعه يرفض الأعداد السالبة أصلاً.

**الفصل 14.** 1. حتى لا يُعاد كتابة تاريخ المخطط، ولا يضيع أي بيانات بسبب التراجع. 2. الحقل الموسوم بـ `#[default]` يجوز حذفه ويستلم القيمة الافتراضية لقاعدة البيانات. 3. بدونه قد تتداخل الصفحات أو تُتخطى صفوف عند تساوي القيم.

**الفصل 15.** 1. حتى لا تكشف قاعدة بيانات مسرّبة رموزاً فعّالة. 2. يعني `401` أنك غير مصادق عليك (لا رمز صالح)؛ ويعني `403` أنك مصادَق عليك لكنك غير مسموح لك. 3. هو مفتاح لإغلاق الواجهة كلها، وليس فحصاً لهوية المتصل.

**الفصل 16.** 1. تُسلسَل المهام وتعمل في عملية أخرى، فلا تنتقل الاتصالات الحية معها. 2. يُسقط العامل المهمة دون تشغيلها. 3. المهمة عمل ينجزه عامل؛ والحدث إعلان بأن شيئاً وقع، وقد يتفاعل معه المستمعون.

**الفصل 17.** 1. يشغّل خط الطلب كاملاً، بما فيه التوجيه والوسطاء ومعالجة الأخطاء. 2. الحقل الذي يجب أن يكون مخفياً مشكلة أمنية إذا تسرّب. 3. حتى تتحكم الاختبارات في الزمن وتتحقق من انتهاء الصلاحية دون انتظار.

**الفصل 18.** 1. المسار والوسيط، ثم الاستخراج والتحقق، ثم الـ handler، ثم الـ action، ثم المورد والغلاف. 2. حتى تعتمد الـ action على بيانات مُتحقَّق منها ومنمّطة فقط، ويمكن اختبارها دون HTTP. 3. التعديل اليدوي يبتعد عن الشيفرة؛ والمولّد يبقيه متزامناً، والاختبارات تتحقق من ذلك.

**الفصل 19.** 1. يشغّل `cargo test` اختبارات التطبيق؛ ويشغّل `scripts/check.sh` التنسيق والتدقيق والاختبارات وفحص التوثيق. 2. الترحيلات للأمام فقط، لذلك تكون النسخة الاحتياطية الطريقة الوحيدة للعودة من تغيير سيئ على بيانات حية. 3. تُظهر الاختبارات السلوك المتوقع؛ أما الأمان فيعتمد أيضاً على مراجعة التهديدات والإعدادات والعملية.
