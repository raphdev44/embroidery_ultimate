from . import (
    __version__,
    cli,
    dashboard,
    fixtures,
    io,
    metrics,
    model,
    report,
    runner,
    scoring,
)

__all__ = [
    "__version__",
    "cli",
    "dashboard",
    "fixtures",
    "io",
    "metrics",
    "model",
    "report",
    "runner",
    "scoring",
]


if __name__ == "__main__":
    raise SystemExit(cli.main())
