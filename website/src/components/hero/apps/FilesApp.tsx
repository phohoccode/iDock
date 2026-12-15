import { ChevronLeft, FileText, Folder, HardDrive } from 'lucide-react';
import type { SimFolderItem } from '../types';

interface FilesAppProps {
  locale: 'en' | 'vi';
  folderItems: SimFolderItem[];
  onGoHome: () => void;
  onTapItem: (label: string) => void;
}

export default function FilesApp({ locale, folderItems, onGoHome, onTapItem }: FilesAppProps) {
  const isVi = locale === 'vi';

  return (
    <div className="flex h-full flex-col bg-[#0d1018] pt-8 text-white">
      {/* iOS Files Nav Bar */}
      <div className="flex items-center justify-between border-b border-white/10 px-2.5 pb-1.5">
        <button
          type="button"
          onClick={onGoHome}
          className="inline-flex cursor-pointer items-center gap-0.5 text-[9px] font-medium text-sky-400"
        >
          <ChevronLeft className="h-3 w-3" />
          <span>{isVi ? 'Trên iPhone' : 'On My iPhone'}</span>
        </button>
        <span className="font-mono text-[8px] text-emerald-400">iDock Sync</span>
      </div>

      {/* Folder Title */}
      <div className="flex items-center justify-between px-3 pt-2 pb-1.5">
        <div>
          <div className="text-[12px] font-bold tracking-tight">iDock</div>
          <div className="flex items-center gap-1 text-[7.5px] text-slate-400">
            <HardDrive className="h-2.5 w-2.5" />
            <span>
              {folderItems.length} {isVi ? 'mục · đồng bộ trực tiếp' : 'items · live synced'}
            </span>
          </div>
        </div>
      </div>

      {/* Live Synced File List */}
      <div className="thin-scrollbar flex-1 space-y-1 overflow-y-auto px-2.5 pb-3">
        {folderItems.map((item) => (
          <button
            key={item.id}
            type="button"
            onClick={() =>
              onTapItem(
                isVi
                  ? `Đang xem ${item.name}`
                  : `Viewing ${item.name}`
              )
            }
            className="flex w-full cursor-pointer items-center justify-between gap-2 rounded-lg border border-white/8 bg-white/[0.04] px-2 py-1.5 text-left transition-colors hover:bg-white/[0.08]"
          >
            <div className="flex min-w-0 items-center gap-1.5">
              {item.kind === 'folder' ? (
                <Folder className="h-3.5 w-3.5 shrink-0 text-sky-400" />
              ) : (
                <FileText className="h-3.5 w-3.5 shrink-0 text-amber-300" />
              )}
              <span className="truncate text-[9px] font-medium text-slate-100">{item.name}</span>
            </div>
            {item.size && (
              <span className="shrink-0 font-mono text-[7.5px] text-slate-400">{item.size}</span>
            )}
          </button>
        ))}

        {folderItems.length === 0 && (
          <div className="py-6 text-center text-[8.5px] text-slate-400">
            {isVi ? 'Thư mục trống — bấm Gửi tệp bên trái' : 'Empty — click Send file on the left'}
          </div>
        )}
      </div>

      <div className="border-t border-white/8 bg-white/[0.02] px-3 py-1.5 text-center text-[7.5px] text-slate-400">
        {isVi ? 'Thử bấm “Gửi tệp” ở Control Hub bên trái' : 'Try clicking “Send file” in Control Hub'}
      </div>
    </div>
  );
}
