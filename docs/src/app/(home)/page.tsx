import Link from "next/link";

export default function HomePage() {
  return (
    <div className="flex flex-col justify-center text-center flex-1 gap-3 p-6">
      <h1 className="text-3xl font-bold">ma.a.lah</h1>
      <p className="text-fd-muted-foreground">
        A Tauri and React rewrite of STEP, on a Rust port of JSword. Milestone
        M0: documentation.
      </p>
      <p>
        <Link href="/docs" className="font-medium underline">
          Read the docs
        </Link>
      </p>
    </div>
  );
}
