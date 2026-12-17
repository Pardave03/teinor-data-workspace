interface DataTableProps {
  columns: string[];
  rows: unknown[][];
  emptyText?: string;
}

export function DataTable({ columns, rows, emptyText = "Sin registros." }: DataTableProps) {
  if (!columns.length) {
    return <div className="p-4 text-sm text-slate-500">{emptyText}</div>;
  }

  return (
    <div className="overflow-auto border border-slate-200 rounded-lg bg-white">
      <table className="w-full text-left border-collapse text-sm">
        <thead className="bg-slate-50 sticky top-0 border-b border-slate-200">
          <tr>
            {columns.map((col) => (
              <th
                key={col}
                className="px-3.5 py-2 font-medium text-slate-600 whitespace-nowrap"
              >
                {col}
              </th>
            ))}
          </tr>
        </thead>
        <tbody className="divide-y divide-slate-100">
          {rows.length === 0 ? (
            <tr>
              <td colSpan={columns.length} className="px-3.5 py-4 text-slate-500">
                {emptyText}
              </td>
            </tr>
          ) : (
            rows.map((row, idx) => (
              <tr key={idx} className="hover:bg-slate-50">
                {row.map((cell, cIdx) => {
                  const isNum = typeof cell === "number";
                  return (
                    <td
                      key={cIdx}
                      className={`px-3.5 py-2 whitespace-nowrap ${
                        isNum ? "text-right tabular-nums" : "text-slate-700"
                      }`}
                    >
                      {cell === null || cell === undefined
                        ? "—"
                        : isNum
                        ? cell.toLocaleString("es-PE")
                        : String(cell)}
                    </td>
                  );
                })}
              </tr>
            ))
          )}
        </tbody>
      </table>
    </div>
  );
}
