
# PE Builder

![rustc](https://img.shields.io/badge/rustc-1.97.0-blue.svg)
![CI](https://github.com/Jozefpodlecki/pe-builder/actions/workflows/ci.yml/badge.svg)

A library for programmatically creating Portable Executable (PE32/PE32+) files.
Build Windows executables and DLLs from scratch with a clean builder pattern API.

## Features

- **Simple builder API** - Fluent interface for constructing PE files
- **Multiple target formats** - x64/x86 executables and DLLs
- **Automatic layout calculation** - Section addresses, alignments, and sizes computed automatically
- **Entry point control** - Set custom entry point RVAs