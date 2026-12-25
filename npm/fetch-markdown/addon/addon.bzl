"""The addon as it ships: for a platform, optimised, and by the name src/core.ts looks for."""

load("@bazel_lib//lib:copy_file.bzl", "COPY_FILE_TOOLCHAINS", "copy_file_action")

def _release_impl(_settings, attr):
    return {
        "//command_line_option:compilation_mode": "opt",
        "//command_line_option:platforms": [str(attr.platform)],
        "@rules_rust//rust/settings:codegen_units": 1,
        "@rules_rust//rust/settings:lto": "fat",
    }

_release = transition(
    implementation = _release_impl,
    inputs = [],
    outputs = [
        "//command_line_option:compilation_mode",
        "//command_line_option:platforms",
        "@rules_rust//rust/settings:codegen_units",
        "@rules_rust//rust/settings:lto",
    ],
)

def _addon_impl(ctx):
    # On Windows there is an import library next to the library itself.
    libraries = [
        file
        for file in ctx.files.library
        if file.extension in ["dll", "dylib", "so"]
    ]
    if len(libraries) != 1:
        fail("expected one library, got", libraries)

    # A copy, not a link: Node.js follows links, and tells an addon by the `.node` at its end.
    copy_file_action(ctx, libraries[0], ctx.outputs.out)
    return [DefaultInfo(files = depset([ctx.outputs.out]))]

addon = rule(
    doc = "Builds a shared library for a platform with the settings of a release.",
    implementation = _addon_impl,
    attrs = {
        "library": attr.label(
            cfg = _release,
            mandatory = True,
        ),
        "out": attr.output(mandatory = True),
        "platform": attr.label(mandatory = True),
    },
    toolchains = COPY_FILE_TOOLCHAINS,
)
