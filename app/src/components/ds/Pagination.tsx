import { Pagination as ArkPagination } from "@ark-ui/react/pagination";
import { Icon } from "./Icon";

/** Previous, the page numbers and Next, with where the person is said under them. */
export function Pagination({
  label,
  count,
  pageSize,
  page,
  onChange,
  compact,
}: {
  label: string;
  /** How many items there are in all. */
  count: number;
  pageSize: number;
  page: number;
  onChange: (page: number) => void;
  /** A phone: fewer numbers, and arrows without words. */
  compact?: boolean;
}) {
  const pages = Math.max(1, Math.ceil(count / pageSize));
  return (
    <div className="mt-4 flex flex-col items-center gap-2">
      <ArkPagination.Root
        className="ml-pages"
        aria-label={label}
        count={count}
        pageSize={pageSize}
        page={page}
        siblingCount={compact ? 0 : 1}
        onPageChange={(d) => onChange(d.page)}
      >
        <ArkPagination.PrevTrigger className="ml-btn ml-btn--secondary" aria-label="Previous page">
          <Icon name="left" size={18} />
          {compact ? null : <span>Previous</span>}
        </ArkPagination.PrevTrigger>
        <ArkPagination.Context>
          {(api) =>
            api.pages.map((item, i) =>
              item.type === "page" ? (
                <ArkPagination.Item key={item.value} {...item} className="ml-btn ml-btn--secondary">
                  {item.value}
                </ArkPagination.Item>
              ) : (
                <ArkPagination.Ellipsis
                  // biome-ignore lint/suspicious/noArrayIndexKey: an ellipsis has only its place
                  key={`gap-${i}`}
                  index={i}
                  className="muted"
                >
                  …
                </ArkPagination.Ellipsis>
              ),
            )
          }
        </ArkPagination.Context>
        <ArkPagination.NextTrigger className="ml-btn ml-btn--secondary" aria-label="Next page">
          {compact ? null : <span>Next</span>}
          <Icon name="right" size={18} />
        </ArkPagination.NextTrigger>
      </ArkPagination.Root>
      <p className="muted" style={{ fontSize: 13 }}>
        Page {page} of {pages.toLocaleString("en")}
      </p>
    </div>
  );
}
