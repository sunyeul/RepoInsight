from dataclasses import dataclass


@dataclass
class User:
    name: str

    def greet(self):
        return f"Hello, {self.name}"

    @property
    def initial(self):
        return self.name[0]


def load_users():
    return []
