# الفصل 6: المجموعات والنصوص

## ستتعلم

- كيف يخزّن `Vec<T>` قائمة قابلة للنمو، وكيف تقرأ عناصرها بأمان.
- كيف يخزّن `HashMap<K, V>` أزواج المفتاح والقيمة.
- لماذا `String` و`&str` مختلفان، وكيف تعمل مع النصوص.

## Vec: قائمة قابلة للنمو

يخزّن `Vec<T>` (يُنطق "فيكتور") قيماً من نوع واحد في قائمة تكبر:

```rust
fn main() {
    let mut scores: Vec<u32> = Vec::new();
    scores.push(90);
    scores.push(75);
    scores.push(88);

    let same_idea: Vec<u32> = vec![90, 75, 88];

    println!("count: {}", scores.len());
    println!("same: {}", scores == same_idea);
}
```

`vec![...]` اختصار لإنشاء `Vec` بقيم.

### القراءة بأمان

الوصول بـ `[]` إلى فهرس خارج النطاق يسبب panic. أما `get` فتُرجع `Option`:

```rust
fn main() {
    let scores = vec![90, 75, 88];

    match scores.get(10) {
        Some(score) => println!("score {score}"),
        None => println!("no score at index 10"),
    }

    if let Some(first) = scores.first() {
        println!("first: {first}");
    }
}
```

### التكرار

```rust
fn main() {
    let mut names = vec!["Ada", "Linus"];
    names.push("Grace");

    for name in &names {
        println!("hello {name}");
    }

    for name in names.iter_mut() {
        *name = "friend";
    }
    println!("{names:?}");
}
```

`&names` يستعير القائمة للقراءة. أما `iter_mut` فيستعير كل عنصر للتعديل. النجمة `*` تُلغي الاستعارة حتى تستطيع الإسناد عبرها. يشرح الفصل 8 المُكرِّرات بعمق.

حذف عنصر يُرجعه: `names.pop()` يحذف الأخير، و`names.remove(index)` يحذف عنصراً تختاره.

## HashMap: مفاتيح وقيم

يجد `HashMap` القيم بسرعة عبر المفتاح. يوجد في `std::collections`:

```rust
use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<String, u32> = HashMap::new();

    stock.insert(String::from("apple"), 5);
    stock.insert(String::from("pear"), 2);

    let apples = stock.get("apple");
    println!("apples: {apples:?}");

    *stock.entry(String::from("pear")).or_insert(0) += 10;
    println!("pears: {}", stock["pear"]);
}
```

`entry(key).or_insert(default)` هي الطريقة الاصطلاحية لـ"أضف إذا كان مفقوداً، ثم حدّث". تظهر باستمرار في الكود الحقيقي.

عدّ الكلمات مثال كلاسيكي:

```rust
use std::collections::HashMap;

fn main() {
    let text = "the cat and the hat";
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    println!("the: {}", counts["the"]);
}
```

## String و&str

في Rust نوعان للنصوص، والفرق بينهما مهم:

| النوع | مملوك؟ | مكانه | الاستخدام المعتاد |
| --- | --- | --- | --- |
| `String` | نعم | الكومة، قابل للنمو | نص تبنيه أو تخزّنه |
| `&str` | لا (مُستعار) | أي مكان | نص تقرؤه فقط، بما في ذلك النصوص الحرفية |

```rust
fn main() {
    let literal: &str = "hello";          // borrowed, fixed
    let mut owned = String::from(literal); // owned, can grow
    owned.push_str(", world");
    println!("{owned}");
}
```

حوّل باستخدام `String::from` أو `.to_string()`، وارجع بـ `&owned` أو `owned.as_str()`.

استخدم `&str` في معاملات الدوال حتى يستطيع المستدعي تمرير أي من النوعين.

### بناء النصوص

تبني `format!` كائن `String` دون طباعته:

```rust
fn main() {
    let first = "Ada";
    let last = "Lovelace";
    let full = format!("{first} {last}");
    println!("{full} has {} characters", full.len());
}
```

### الحروف ليست بايتات

تعدّ `len()` **البايتات** لا الحروف. العربية والرموز التعبيرية تستخدم عدة بايتات لكل حرف. للمرور على الحروف استخدم `chars()`:

```rust
fn main() {
    let word = "مرحبا";
    println!("bytes: {}", word.len());
    println!("characters: {}", word.chars().count());

    for ch in "🦀 Rust".chars() {
        print!("[{ch}]");
    }
    println!();
}
```

تقسيم النص عند فهرس بايت يقسم حرفاً يسبب panic، لذلك فضّل `chars()` في العمل على مستوى الحروف.

## جرّب بنفسك

1. خزّن خمسة أعداد في `Vec`، ثم اطبع الأكبر دون ترتيب (تلميح: كرّر وقارن، أو استخدم `iter().max()`).
2. ابنِ `HashMap<String, Vec<String>>` يجمع الأسماء حسب حرفها الأول.
3. عُدّ الحروف والبايتات في اسمك، بما فيها أي حروف غير إنجليزية.

## نقطة تحقق

1. لماذا يُرجع `get` قيمة `Option` بينما `[]` يسبب panic؟
2. ما الفرق بين `String` و`&str`، وأيهما يكون عادةً نوع معامل الدالة؟
3. ماذا يفعل `*counts.entry(word).or_insert(0) += 1` في سطر واحد؟
