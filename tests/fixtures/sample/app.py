import asyncio

from pkg.models import User


async def main():
    print(User("Ada").greet())


if __name__ == "__main__":
    asyncio.run(main())
