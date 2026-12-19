use ports::Person;

pub(super) fn person(value: ccvcslib::Person) -> Person {
    Person {
        name: value.name,
        email: value.email,
        date: value.date,
    }
}
