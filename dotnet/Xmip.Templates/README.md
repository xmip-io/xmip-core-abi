# Xmip.Templates

`dotnet new` templates for Xmip (ADR-0075).

```powershell
dotnet new install Xmip.Templates
dotnet new xmip-module --name Orders
cd Orders
dotnet test --solution Orders.slnx
dotnet publish Orders --runtime linux-x64
```

The test runs in the module's own folder: its `global.json` asks for
SDK 11.0.101 or a later feature band and puts `dotnet test` on
Microsoft.Testing.Platform, and the SDK reads a
`global.json` from the folder it runs in, or one above it.

`xmip-module` gives a Module with one Promote unit, `OrderNumber`, which
promotes a JSON order's `number` into the Message's context at receive, and
its test. Published, the project is a native library compiled ahead of time,
which a Xmip node opens through the C ABI exactly as it opens a Rust module,
and beside it its `[[modules]]` entry for the cluster's configuration,
`Orders.module.xmip`. The unit is written over `Xmip.Module`, which the
module names at this package's own version: the two are packed together, from
one repository, at one version.

Apache-2.0, as `Xmip.Module` is: what `dotnet new` writes becomes the
developer's own project, to license as they choose (ADR-0075). The rest of
Xmip is AGPL-3.0-or-later.
