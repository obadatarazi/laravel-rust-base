# الفصل 8: الإغلاقات (Closures) والمُكرِّرات (Iterators)

## ستتعلم

- كيف أن **الإغلاق (closure)** دالة صغيرة بلا اسم، يمكنها التقاط المتغيرات.
- كيف تعالج **المُكرِّرات (iterators)** سلسلة خطوة بخطوة، بشكل كسول (lazy).
- كيف تتكامل `map` و`filter` و`fold` و`collect` في سلاسل واضحة.

## الإغلاقات (Closures)

يُكتب الإغلاق بالصيغة `|parameters| body`:

```rust
fn main() {
    let add_one = |x: i32| x + 1;
    println!("{}", add_one(4));
}
```

أنواع معاملات الإغلاق اختيارية عندما يستطيع المترجم استنتاجها. ويمكن للإغلاق أن يستخدم متغيرات من المكان الذي كُتب فيه، وهذا ما يسمى **الالتقاط (capturing)**:

```rust
fn main() {
    let bonus = 10;
    let with_bonus = |score: u32| score + bonus;
    println!("{}", with_bonus(75));
}
```

يمكن تمرير إغلاق إلى دالة. وتصف القيود العامة نوعه:

- `Fn` يقرأ القيم الملتقطة.
- `FnMut` يغيّرها.
- `FnOnce` يستهلكها، ولا يُستدعى إلا مرة واحدة.

```rust
fn apply_twice<F: Fn(i32) -> i32>(f: F, value: i32) -> i32 {
    f(f(value))
}

fn main() {
    println!("{}", apply_twice(|x| x * 3, 2));
}
```

استخدم `move` لأخذ ملكية القيم الملتقطة، وهو ضروري عندما يعيش الإغلاق أطول من النطاق الحالي، مثل داخل thread جديد (الفصل 10):

```rust
fn main() {
    let label = String::from("report");
    let show = move || println!("{label}");
    show();
}
```

## المُكرِّرات (Iterators)

**المُكرِّر (iterator)** ينتج سلسلة من القيم، واحدة تلو الأخرى. المُكرِّرات **كسولة (lazy)**: لا يحدث شيء حتى يستهلكها شيء ما.

```rust
fn main() {
    let numbers = vec![1, 2, 3];

    let mut it = numbers.iter();
    println!("{:?}", it.next());
    println!("{:?}", it.next());
}
```

تُرجع `next()` قيمة `Option<&T>`: `Some` لكل قيمة، ثم `None` عند النهاية.

حلقات `for` تستخدم المُكرِّرات داخلياً:

```rust
fn main() {
    let names = ["Ada", "Linus"];
    for name in names.iter() {
        println!("{name}");
    }
}
```

## المحوِّلات (Adapters) والمستهلكات (Consumers)

**المحوِّلات** تعدّل المُكرِّر وتُرجع مُكرِّراً جديداً. **المستهلكات** تنهيه وتُرجع نتيجة نهائية.

| النوع | الدالة | تفعل |
| --- | --- | --- |
| محوِّل | `map(f)` | تحوّل كل قيمة |
| محوِّل | `filter(p)` | تُبقي القيم التي يكون فيها `p` صحيحاً |
| محوِّل | `enumerate()` | تقرن كل قيمة بفهرسها |
| محوِّل | `take(n)` | تُبقي أول `n` قيمة |
| مستهلك | `collect()` | تجمع القيم في `Vec` أو `String` أو `HashMap` وغيرها |
| مستهلك | `sum()`، `count()`، `max()` | تلخّص القيم |
| مستهلك | `fold(init, f)` | تراكم قيمة واحدة |

هذه سلسلة نموذجية:

```rust
fn main() {
    let scores: Vec<u32> = vec![42, 77, 91, 58, 85];

    let passing: Vec<u32> = scores
        .iter()
        .filter(|&&s| s >= 60)
        .map(|s| s + 5)
        .collect();

    println!("{passing:?}");
}
```

يتلقى `filter` مرجعاً إلى مرجع، ولهذا النمط هو `|&&s|`. اقرأه كالتالي: "أزل المرجع مرتين لتحصل على الرقم".

الجمع والعد:

```rust
fn main() {
    let prices = [12.5, 3.0, 7.25];
    let total: f64 = prices.iter().sum();
    let expensive = prices.iter().filter(|p| **p > 5.0).count();

    println!("total = {total:.2}, expensive items = {expensive}");
}
```

التراكم بـ `fold`:

```rust
fn main() {
    let words = ["hello", "brave", "world"];
    let sentence = words.iter().fold(String::new(), |mut acc, word| {
        if !acc.is_empty() {
            acc.push(' ');
        }
        acc.push_str(word);
        acc
    });
    println!("{sentence}");
}
```

استخدم `enumerate` عندما تحتاج إلى المواضع:

```rust
fn main() {
    let steps = ["install", "configure", "deploy"];
    for (index, step) in steps.iter().enumerate() {
        println!("{}. {step}", index + 1);
    }
}
```

## لماذا المُكرِّرات بدلاً من الحلقات؟

يُترجم الاثنان إلى شيفرة آلة متشابهة جداً. تُفضَّل المُكرِّرات لأن:

- الغرض واضح في سلسلة واحدة (تصفية، تحويل، تجميع)؛
- لا يوجد فهرس يمكن أن تخطئ فيه؛
- يستطيع المترجم فحص الأنواع في كل خطوة.

اكتب حلقة عادية عندما تكون أوضح، مثلاً عندما تحدّث عدة متغيرات معاً.

## جرّب بنفسك

1. بالنظر إلى `let numbers = vec![3, 8, 1, 9, 4];`، أنتج `Vec` بمربعات الأعداد الزوجية.
2. بالنظر إلى `Vec<String>` من الأسماء، اجمع الأسماء التي يزيد طولها على 3 حروف في `Vec<&str>` جديد.
3. استخدم `fold` لإيجاد أطول كلمة في جملة.

## نقطة تحقق

1. ماذا تعني "كسولة (lazy)" بالنسبة للمُكرِّرات؟
2. ما الفرق بين المحوِّل والمستهلك؟
3. لماذا يحتاج `filter` غالباً إلى الأنماط `|&x|` أو `|&&x|`؟
