function GroupList({ groups, activeGroup, onGroupSelect, isLoading, onRefresh, token }) {

  if (isLoading) {
    return (
      <div className="text-center p-4">
        <div className="spinner-border text-primary" role="status">
          <span className="visually-hidden">Caricamento gruppi...</span>
        </div>
        <div className="mt-2 text-muted fw-semibold">Caricamento gruppi...</div>
      </div>
    );
  }

    if (groups.length === 0) {
    return (
      <div className="text-center p-4">
        <div className="d-inline-flex align-items-center justify-content-center icon-circle rounded-circle shadow-sm mb-3" style={{width: '60px', height: '60px'}}>
          <i className="bi bi-people text-muted" style={{fontSize: '1.8rem'}}></i>
        </div>
        <p className="text-muted mb-3 fw-semibold">
          Nessun gruppo disponibile.<br />
          Crea il tuo primo gruppo!
        </p>
        {onRefresh && (
          <button 
            onClick={onRefresh}
            className="btn btn-outline-primary btn-sm rounded-pill d-flex align-items-center mx-auto"
          >
            <i className="bi bi-arrow-clockwise me-2"></i>
            Aggiorna
          </button>
        )}
      </div>
    );
  }

  return (
    <div className="list-group list-group-flush">
      {groups.map((group) => (
        <button
          key={group.id}
          type="button"
          className={`list-group-item list-group-item-action border-0 rounded-3 mb-2 ${
            activeGroup?.id === group.id ? 'active' : ''
          }`}
          style={{
            background: activeGroup?.id === group.id 
              ? 'var(--accent)'
              : '#ffffff',
            border: activeGroup?.id === group.id ? 'none' : '1px solid #e9ecef'
          }}
          onClick={() => onGroupSelect(group)}
        >
          <div className="d-flex align-items-center">
            <div className={`d-inline-flex align-items-center justify-content-center rounded-circle me-3 icon-circle`} style={{
                width: '45px', 
                height: '45px'
              }}>
              <i className={`bi bi-people-fill`} style={{fontSize: '1.1rem'}}></i>
            </div>
            <div className="flex-grow-1 text-start">
              <div className={`fw-bold mb-1 ${
                activeGroup?.id === group.id ? 'text-white' : ''
              }`} style={{
                color: activeGroup?.id === group.id ? 'white' : 'var(--accent)'
              }}>
                {group.name}
              </div>
              <small className={`${
                activeGroup?.id === group.id ? 'text-white opacity-75-custom' : 'text-muted'
              }`}>
                <i className="bi bi-calendar3 me-1"></i>
                {new Date(group.created_at).toLocaleDateString('it-IT')}
              </small>
            </div>
            {activeGroup?.id === group.id && (
              <i className="bi bi-chevron-right text-white"></i>
            )}
          </div>
        </button>
      ))}
    </div>
  );
}

export default GroupList;