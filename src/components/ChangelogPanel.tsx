import { useEffect, useState } from 'react';
import type {
  BranchCommitSummary,
  ChangelogCategory,
  InlineToken,
  StructuredChangelog,
} from '../types';

export type ChangelogTab = 'changelog' | 'releaseNotes' | 'commits';

interface ChangelogPanelProps {
  changelog: StructuredChangelog | null;
  releaseNotes?: StructuredChangelog | null;
  newCommits?: BranchCommitSummary[];
  branchLabel?: string | null;
  emptyHint?: string;
  compact?: boolean;
  onOpenReleaseUrl: (url: string) => void;
  onOpenExpanded?: () => void;
}

const CATEGORY_LABEL: Record<ChangelogCategory, string> = {
  added: 'Přidáno',
  fixed: 'Opravy',
  changed: 'Změny',
  perf: 'Výkon',
  other: 'Poznámka',
};

function renderInlineTokens(
  tokens: InlineToken[],
  onOpenReleaseUrl: (url: string) => void
) {
  return tokens.map((tok, idx) => {
    switch (tok.kind) {
      case 'bold':
        return (
          <strong key={idx} style={{ color: 'var(--text-main)' }}>
            {tok.text}
          </strong>
        );
      case 'code':
        return (
          <code key={idx} className="inline-code-chip">
            {tok.text}
          </code>
        );
      case 'link':
        return (
          <button
            key={idx}
            type="button"
            className="inline-link"
            onClick={() => onOpenReleaseUrl(tok.url)}
          >
            {tok.text}
          </button>
        );
      case 'text':
      default:
        return <span key={idx}>{tok.text}</span>;
    }
  });
}

export function ChangelogPanel({
  changelog,
  releaseNotes = null,
  newCommits = [],
  branchLabel = null,
  emptyHint,
  compact = false,
  onOpenReleaseUrl,
  onOpenExpanded,
}: ChangelogPanelProps) {
  const [tab, setTab] = useState<ChangelogTab>(
    changelog ? 'changelog' : releaseNotes ? 'releaseNotes' : 'changelog'
  );
  const [showOlderSections, setShowOlderSections] = useState(!compact);

  useEffect(() => {
    if (tab === 'changelog' && !changelog && releaseNotes) {
      setTab('releaseNotes');
    } else if (tab === 'releaseNotes' && !releaseNotes && changelog) {
      setTab('changelog');
    }
  }, [tab, changelog, releaseNotes]);

  const activeDoc = tab === 'releaseNotes' ? releaseNotes : changelog;
  const visibleSections =
    activeDoc && compact && !showOlderSections
      ? activeDoc.sections.slice(0, 1)
      : activeDoc?.sections ?? [];

  const renderSections = (doc: StructuredChangelog | null, missingText: string) => {
    if (!doc || doc.sections.length === 0) {
      return (
        <div className="empty-state">
          <strong>Poznámky ke změnám nejsou k dispozici</strong>
          <span>{missingText}</span>
        </div>
      );
    }

    const sectionsToDraw =
      compact && !showOlderSections ? doc.sections.slice(0, 1) : doc.sections;

    return (
      <div className="changelog-sections">
        {sectionsToDraw.map((sec, sIdx) => {
          const items =
            compact && !showOlderSections && sIdx === 0
              ? sec.items.slice(0, 8)
              : sec.items;

          return (
            <div key={`${sec.title}-${sIdx}`} className="changelog-section-block">
              <div className="changelog-section-header">
                <span className="changelog-section-title">{sec.title}</span>
                {sec.date && <span className="badge badge-sea">{sec.date}</span>}
              </div>

              {items.length === 0 ? (
                <span className="field-hint">Tato sekce neobsahuje odrážky.</span>
              ) : (
                <div className="changelog-items">
                  {items.map((item, iIdx) => (
                    <div key={iIdx} className="changelog-item-row">
                      <span className={`changelog-cat changelog-cat-${item.category}`}>
                        {CATEGORY_LABEL[item.category]}
                      </span>
                      <span style={{ minWidth: 0 }}>
                        {renderInlineTokens(item.tokens, onOpenReleaseUrl)}
                      </span>
                    </div>
                  ))}
                  {compact && !showOlderSections && sec.items.length > 8 && (
                    <div className="field-hint">
                      … a dalších {sec.items.length - 8} položek v této sekci.
                    </div>
                  )}
                </div>
              )}
            </div>
          );
        })}

        {compact && doc.sections.length > 1 && (
          <div className="inline-group">
            <button
              type="button"
              className="btn"
              onClick={() => setShowOlderSections((v) => !v)}
            >
              {showOlderSections
                ? 'Skrýt starší sekce'
                : `Rozbalit předchozí sekce (${doc.sections.length - 1})`}
            </button>
          </div>
        )}
      </div>
    );
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
      <div className="card-header-row" style={{ marginBottom: 0 }}>
        <div className="segmented" role="tablist" aria-label="Zdroj novinek">
          <button
            type="button"
            role="tab"
            aria-selected={tab === 'changelog'}
            className={tab === 'changelog' ? 'active' : ''}
            onClick={() => setTab('changelog')}
          >
            Changelog
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === 'releaseNotes'}
            className={tab === 'releaseNotes' ? 'active' : ''}
            onClick={() => setTab('releaseNotes')}
          >
            Release notes
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === 'commits'}
            className={tab === 'commits' ? 'active' : ''}
            onClick={() => setTab('commits')}
          >
            Nové commity{newCommits.length > 0 ? ` (${newCommits.length})` : ''}
          </button>
        </div>

        <div className="inline-group">
          {tab !== 'commits' && visibleSections.length > 0 && activeDoc && (
            <span className="field-hint">{activeDoc.sourceLabel}</span>
          )}
          {onOpenExpanded && (
            <button type="button" className="btn btn-sea" onClick={onOpenExpanded}>
              Zobrazit celý changelog
            </button>
          )}
        </div>
      </div>

      {tab === 'changelog' &&
        renderSections(
          changelog,
          emptyHint ??
            'Připojte lokální dev repozitář nebo sestavte větev přes interní git-cache.'
        )}

      {tab === 'releaseNotes' &&
        renderSections(
          releaseNotes,
          'Zatím nejsou načtené poznámky k vydání (GitHub Releases).'
        )}

      {tab === 'commits' && (
        <div className="changelog-sections">
          {newCommits.length === 0 ? (
            <div className="empty-state">
              <strong>Žádné nové commity k zobrazení</strong>
              <span>
                {branchLabel
                  ? `Pro větev ${branchLabel} zatím nejsou zjištěny žádné nové commity oproti nainstalovanému slotu (klikněte na Aktualizovat).`
                  : 'Klikněte na „Aktualizovat“ pro porovnání sledovaných větví na GitHubu.'}
              </span>
            </div>
          ) : (
            <div className="changelog-section-block">
              <div className="changelog-section-header">
                <span className="changelog-section-title">
                  {branchLabel ? `Rozdíl větve ${branchLabel}` : 'Nové commity'}
                </span>
                <span className="badge badge-sea">{newCommits.length} commitů</span>
              </div>
              <div className="changelog-items">
                {newCommits.map((c, idx) => (
                  <div key={`${c.shortSha}-${idx}`} className="changelog-item-row">
                    <code className="inline-code-chip">{c.shortSha}</code>
                    <span>{c.message}</span>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
