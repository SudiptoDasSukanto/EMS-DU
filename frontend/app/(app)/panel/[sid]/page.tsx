'use client';
import { PanelDetail } from '@/components/views/dept';

export default function Page({ params }: { params: any }) {
  return <PanelDetail sid={params.sid} />;
}
