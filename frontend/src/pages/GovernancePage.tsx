import { Shield, Users } from "lucide-react";
import { PageHeader } from "../components/PageHeader";
import { MockDataBanner } from "../components/MockDataBanner";
import {
  DEFAULT_PERMISSIONS,
  DEFAULT_ROLES,
  DEFAULT_USERS,
} from "../data/tempData";

interface GovernancePageProps {
  view: "users-roles" | "permissions";
  showMockNotices: boolean;
}

const PERM_BADGE: Record<string, string> = {
  Full: "bg-emerald-100 text-emerald-800",
  Write: "bg-blue-100 text-blue-800",
  Read: "bg-slate-100 text-slate-700",
  None: "bg-red-50 text-red-600",
};

export function GovernancePage({ view, showMockNotices }: GovernancePageProps) {
  return (
    <div className="p-7 max-w-6xl space-y-6">
      <PageHeader
        title={view === "users-roles" ? "Users & Roles" : "Permissions"}
        description={
          view === "users-roles"
            ? "Visualización de usuarios del workspace y roles asignados."
            : "Matriz referencial de permisos por rol y módulo del sistema."
        }
        badge="temporal"
        badgeLabel="Vista temporal · sin autenticación real"
      />

      <MockDataBanner
        visible={showMockNotices}
        message="Pendiente de autenticación y control de acceso en backend. Los usuarios, roles y permisos mostrados aquí son datos temporales solo de referencia visual."
      />

      {view === "users-roles" ? (
        <div className="space-y-6">
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
            {DEFAULT_ROLES.map((role) => (
              <div key={role.id} className="border border-slate-200 rounded-lg p-4 bg-white space-y-2">
                <div className="flex items-center justify-between">
                  <span className="inline-flex items-center gap-1.5 text-xs font-semibold text-slate-800">
                    <Shield size={14} className="text-brand" /> {role.name}
                  </span>
                  <span className="px-2 py-0.5 rounded-full bg-slate-100 text-[10px] font-medium text-slate-600">
                    {role.level}
                  </span>
                </div>
                <p className="text-xs text-slate-500">{role.description}</p>
                <div className="text-[11px] text-slate-400">
                  {role.usersCount} {role.usersCount === 1 ? "usuario" : "usuarios"} asignados
                </div>
              </div>
            ))}
          </div>

          <div className="space-y-2">
            <h3 className="text-sm font-semibold text-slate-800 inline-flex items-center gap-2">
              <Users size={15} className="text-brand" /> Usuarios (Temporal)
            </h3>
            <div className="border border-slate-200 rounded-lg overflow-auto bg-white">
              <table className="w-full text-left text-sm border-collapse">
                <thead className="bg-slate-50 border-b border-slate-200">
                  <tr>
                    <th className="px-4 py-2 font-medium text-slate-600">Nombre</th>
                    <th className="px-4 py-2 font-medium text-slate-600">Correo</th>
                    <th className="px-4 py-2 font-medium text-slate-600">Rol</th>
                    <th className="px-4 py-2 font-medium text-slate-600">Estado</th>
                    <th className="px-4 py-2 font-medium text-slate-600">Último acceso</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-100">
                  {DEFAULT_USERS.map((u) => (
                    <tr key={u.id} className="hover:bg-slate-50">
                      <td className="px-4 py-2.5 font-medium text-slate-800">{u.fullName}</td>
                      <td className="px-4 py-2.5 text-xs text-slate-500">{u.email}</td>
                      <td className="px-4 py-2.5">
                        <span className="px-2 py-0.5 rounded bg-brand-soft text-brand text-xs font-medium">
                          {u.role}
                        </span>
                      </td>
                      <td className="px-4 py-2.5">
                        <span
                          className={`px-2 py-0.5 rounded-full text-xs ${
                            u.status === "Activo"
                              ? "bg-green-100 text-green-800"
                              : "bg-slate-100 text-slate-500"
                          }`}
                        >
                          {u.status}
                        </span>
                      </td>
                      <td className="px-4 py-2.5 text-xs text-slate-400">{u.lastAccess}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        </div>
      ) : (
        <div className="border border-slate-200 rounded-lg overflow-auto bg-white">
          <table className="w-full text-left text-sm border-collapse">
            <thead className="bg-slate-50 border-b border-slate-200">
              <tr>
                <th className="px-4 py-2.5 font-medium text-slate-600">Categoría</th>
                <th className="px-4 py-2.5 font-medium text-slate-600">Módulo</th>
                <th className="px-4 py-2.5 font-medium text-slate-600 text-center">ACCOUNTADMIN</th>
                <th className="px-4 py-2.5 font-medium text-slate-600 text-center">DATA_ENGINEER</th>
                <th className="px-4 py-2.5 font-medium text-slate-600 text-center">BI_ANALYST</th>
                <th className="px-4 py-2.5 font-medium text-slate-600 text-center">VIEWER</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {DEFAULT_PERMISSIONS.map((perm) => (
                <tr key={perm.module} className="hover:bg-slate-50">
                  <td className="px-4 py-2.5 text-[11px] font-semibold text-slate-400 uppercase">
                    {perm.category}
                  </td>
                  <td className="px-4 py-2.5 font-medium text-slate-800">{perm.module}</td>
                  {(["admin", "engineer", "analyst", "viewer"] as const).map((k) => (
                    <td key={k} className="px-4 py-2.5 text-center">
                      <span
                        className={`px-2.5 py-0.5 rounded-full text-xs font-medium ${
                          PERM_BADGE[perm[k]]
                        }`}
                      >
                        {perm[k]}
                      </span>
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
