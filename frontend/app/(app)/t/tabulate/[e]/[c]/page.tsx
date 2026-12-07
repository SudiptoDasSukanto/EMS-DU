'use client';
import { MarksEntry } from '@/components/views/teacher';

export default function Page({ params }: { params: any }) {
  return <MarksEntry exam={params.e} course={params.c} provider="Tabulator" back="/t/tabulator" />;
}
