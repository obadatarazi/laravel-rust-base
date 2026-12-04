# الفصل 10: التزامن (Concurrency) وغير المتزامن (Async)

## ستتعلم

- كيف تشغّل عملاً على عدة threads باستخدام `std::thread`.
- كيف تمرر القنوات (channels) الرسائل بأمان بين الـ threads.
- كيف يشارك `Arc` و`Mutex` البيانات القابلة للتعديل، وما الذي يضيفه `async`/`await` فوق ذلك.

## الـ Threads

**الـ thread** يشغّل كوداً إلى جانب كود آخر. تبدأه `thread::spawn`، وتنتظر `join` حتى ينتهي:

```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("worker {i}");
        }
    });

    println!("main keeps going");
    handle.join().unwrap();
}
```

قد يتغير ترتيب الخرج من تشغيل لآخر. هذه طبيعة الـ threads.

لاستخدام قيمة من `main` داخل الـ thread، انقلها إليه:

```rust
use std::thread;

fn main() {
    let name = String::from("Ada");
    let handle = thread::spawn(move || {
        println!("hello {name}");
    });
    handle.join().unwrap();
}
```

بدون `move`، سيستعير الإغلاق `name`، وسيرفض المترجم ذلك، لأن الـ thread قد يعيش أطول من `name`.

## القنوات (Channels): تمرير الرسائل

**القناة (channel)** لها مُرسِل ومستقبِل. شارك البيانات بإرسالها بدلاً من مشاركة الذاكرة:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send(id * 10).unwrap();
        });
    }
    drop(tx);

    let mut results: Vec<i32> = rx.iter().collect();
    results.sort();
    println!("{results:?}");
}
```

تعني `mpsc` عدة منتجين ومستهلكاً واحداً. مهم جداً `drop(tx)`: لا ينهي المستقبِل حلقته إلا عندما يختفي كل المُرسِلين.

## الحالة المشتركة: `Arc` و`Mutex`

عندما يجب أن تعدّل الـ threads القيمة نفسها، اجمع نوعين:

- يسمح `Mutex<T>` لـ thread واحد في كل مرة بتغيير `T`. استدعِ `lock()` للوصول إليها؛ يُفكّ القفل تلقائياً عندما يخرج الحارس (guard) من نطاقه.
- `Arc<T>` هو `Rc` آمن بين الـ threads (عدّ مراجع ذري).

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for _ in 0..5 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut n = counter.lock().unwrap();
            *n += 1;
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("result: {}", *counter.lock().unwrap());
}
```

الخرج دائماً `result: 5`. ينتظر كل thread دوره عند القفل.

استخدام `Rc` بدلاً من `Arc` مرفوض، لأن عداد `Rc` غير آمن عبر الـ threads:

```rust,fails
use std::rc::Rc;
use std::sync::Mutex;
use std::thread;

fn main() {
    let counter = Rc::new(Mutex::new(0));
    let c = Rc::clone(&counter);
    let handle = thread::spawn(move || {
        *c.lock().unwrap() += 1;
    });
    handle.join().unwrap();
}
```

يقول الخطأ إن `Rc<Mutex<i32>>` لا يمكن إرساله بأمان بين الـ threads. يوقف المترجم سباق البيانات قبل أن يحدث. هذا ما يقصده الناس بـ *التزامن الجريء (fearless concurrency)*.

## Async و Await

الـ threads ثقيلة: لكل منها مكدسه الخاص. من أجل آلاف اتصالات الشبكة، تستخدم Rust **async** بدلاً منها. تُرجع الدالة `async fn` *مستقبلاً (future)*، أي قيمة تكتمل لاحقاً. ينتظر `.await` دون أن يحجب الـ thread.

تعرّف المكتبة القياسية في Rust المستقبلات، لكنها لا توفر بيئة تشغيل (runtime) لتنفيذها. تستخدم المشاريع الحقيقية بيئة مثل **Tokio**، وتقوم عليها Laravel for Rust:

```rust,snippet
use std::time::Duration;

async fn fetch_price(item: &str) -> u32 {
    tokio::time::sleep(Duration::from_millis(100)).await;
    if item == "coffee" { 4 } else { 10 }
}

#[tokio::main]
async fn main() {
    let (a, b) = tokio::join!(fetch_price("coffee"), fetch_price("tea"));
    println!("{} {}", a, b);
}
```

ينتظر البحثان في الوقت نفسه، فيستغرق البرنامج كله حوالي 100 ms بدلاً من 200 ms. يشغّل السمة `#[tokio::main]` بيئة التشغيل. هذا المقطع جزئي لأنه يحتاج إلى حزمة `tokio`، التي تضيفها بالأمر `cargo add tokio --features full`.

قواعد يجب تذكرها:

- لا تحجب داخل الكود غير المتزامن. حلقة متزامنة طويلة أو `std::thread::sleep` توقف كل المهام على ذلك الـ thread. استخدم `tokio::time::sleep` بدلاً منها.
- الدوال غير المتزامنة لا تفعل شيئاً حتى تُنتظر (`await`) أو تُشغَّل (`spawn`).
- الأقفال التي تُمسك عبر `.await` قد تسبب deadlock. أبقِ الحارس قصيراً، أو استخدم `tokio::sync::Mutex`.

## اختيار الأداة المناسبة

| الموقف | الأداة |
| --- | --- |
| عدد قليل من المهام الثقيلة تعمل بالتوازي | الـ threads، `thread::spawn` |
| تمرير النتائج من العمال إلى مكان واحد | القنوات، `mpsc` |
| عداد أو ذاكرة تخزين مؤقت مشتركة | `Arc<Mutex<T>>` |
| طلبات شبكة كثيرة تنتظر | `async`/`await` مع بيئة تشغيل |

## جرّب بنفسك

1. شغّل أربعة threads يحسب كل منها مربع رقم. اجمع النتائج عبر قناة واطبعها مرتبة.
2. استخدم `Arc<Mutex<Vec<String>>>` بحيث يضيف ثلاثة threads أسماءها إلى القائمة. اطبع القائمة بعد `join`.
3. قارن الوقت الكلي لـ `tokio::join!` مع نسخة متسلسلة تستخدم `.await` مرتين.

## نقطة تحقق

1. لماذا يظهر `move` في إغلاقات `thread::spawn`؟
2. ما الفرق بين `Rc` و`Arc`؟
3. لماذا لا ينبغي أن تحجب أبداً داخل الكود غير المتزامن؟

---

**اكتمل الجزء الأول.** تعرف الآن لغة Rust نفسها. ينقل الجزء الثاني هذا إلى Laravel for Rust، بدءاً من تخطيط الإطار في الفصل 11.
