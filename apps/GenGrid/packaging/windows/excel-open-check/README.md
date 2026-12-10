# Excel open check

Saves workbooks with `gengrid-cli` and opens each result in real Excel (COM), recording per file `PASS` or the
exact failure. Windows with Excel only. See `check.ps1` for the options.

```powershell
.\check.ps1 -Cli C:\gengrid\gengrid-cli.exe -Inputs C:\workbooks -Csv result.csv
```

Inputs are any `.xlsx`/`.xlsm` (the synthetic `gengrid/` fixtures in a public fixtures repo are a good start); each
`*.jsonl` here is a feature scenario run on the Sales sample. Add a scenario by dropping in another `.jsonl`
(`gengrid-cli run --script` format). Results: `Original` is the input opened in Excel (so a file Excel itself
rejects or loads slowly isn't blamed on GenGrid), `Saved` is the GenGrid-saved copy.
