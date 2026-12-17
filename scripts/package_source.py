#!/usr/bin/env python3
"""Package the complete GitHub-ready source without compiled executables or caches."""
from package_release import package_cli


if __name__ == "__main__":
    package_cli(source=True)
