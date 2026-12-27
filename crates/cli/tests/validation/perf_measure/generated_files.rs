pub fn generated_files(changed: bool) -> Vec<(String, String)> {
    (0..1000)
        .map(|n| {
            let (path, base, extra) = match n % 3 {
                0 => (format!("src/m{n:04}.rs"), RUST, RUST_EXTRA),
                1 => (format!("py/m{n:04}.py"), PYTHON, PYTHON_EXTRA),
                _ => (format!("Sources/M{n:04}.swift"), SWIFT, SWIFT_EXTRA),
            };
            let mut text = base.to_owned();
            if changed && n % 10 == 0 {
                text.push_str(extra);
            }
            (path, text.replace("{n}", &n.to_string()))
        })
        .collect()
}

const RUST: &str = r#"pub struct Order {
    pub id: u64,
    pub is_paid: bool,
}

pub fn order_{n}(key: &str) -> Order {
    Order {
        id: key.parse().unwrap(),
        is_paid: false,
    }
}

pub fn unpaid_{n}(orders: &[Order]) -> Vec<u64> {
    orders.iter()
        .filter(|order| !order.is_paid)
        .map(|order| order.id)
        .collect()
}

pub fn settle_{n}(orders: &mut [Order], id: u64) {
    for order in orders {
        if order.id == id {
            order.is_paid = true;
        }
    }
}
"#;

const RUST_EXTRA: &str = r#"
pub fn latest_{n}(orders: &[Order]) -> &Order {
    orders.last().unwrap()
}
"#;

const PYTHON: &str = r#"def quantity_{n}(x):
    if x == None:
        return 0
    return max(0, int(x))


def subtotal_{n}(items):
    total = 0
    for price, count in items:
        total += price * quantity_{n}(count)
    return total


def discount_{n}(amount):
    if amount >= 500:
        return 50
    if amount >= 100:
        return 5
    return 0


def payable_{n}(items):
    amount = subtotal_{n}(items)
    return amount - discount_{n}(amount)
"#;

const PYTHON_EXTRA: &str = r#"

def missing_price_{n}(x):
    return x == None
"#;

const SWIFT: &str = r#"func quantity{n}(_ value: Any) -> Int {
    let count = value as! Int
    return max(0, count)
}

func subtotal{n}(_ items: [(Int, Any)]) -> Int {
    var total = 0
    for (price, count) in items {
        total += price * quantity{n}(count)
    }
    return total
}

func discount{n}(_ amount: Int) -> Int {
    if amount >= 500 {
        return 50
    }
    if amount >= 100 {
        return 5
    }
    return 0
}

func payable{n}(_ items: [(Int, Any)]) -> Int {
    let amount = subtotal{n}(items)
    return amount - discount{n}(amount)
}
"#;

const SWIFT_EXTRA: &str = r#"
func price{n}(_ value: Any) -> Int {
    return value as! Int
}
"#;
