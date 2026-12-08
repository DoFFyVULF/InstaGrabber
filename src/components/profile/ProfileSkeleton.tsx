export function ProfileSkeleton() {
  return (
    <div className="profile" aria-busy="true" aria-label="Loading profile">
      <div className="phead phead--skeleton">
        <div className="phead__main">
          <span className="skeleton phead__avatar" />
          <div className="phead__body">
            <span className="skeleton" style={{ width: 190, height: 18 }} />
            <span className="skeleton" style={{ width: 110, height: 11 }} />
            <span className="skeleton" style={{ width: 320, height: 11 }} />
            <span className="skeleton" style={{ width: 240, height: 11 }} />
            <span className="skeleton" style={{ width: 210, height: 13 }} />
          </div>
          <span className="skeleton" style={{ width: 132, height: 30 }} />
        </div>
      </div>

      <div className="profile__bar">
        <span className="skeleton" style={{ width: 218, height: 30 }} />
        <span className="skeleton" style={{ width: 72, height: 26 }} />
      </div>

      <div className="pgrid">
        {Array.from({ length: 12 }, (_, index) => (
          <span key={index} className="skeleton pgrid__placeholder" />
        ))}
      </div>
    </div>
  );
}
