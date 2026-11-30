def share(to_pay, people):
    """Each person's share, in whole cents."""
    return to_pay // people


def main():
    print(f"Each of 3 pays {share(5445, 3)} cents")
    print(f"Each of 4 pays {share(5445, 4)} cents")


if __name__ == "__main__":
    main()
