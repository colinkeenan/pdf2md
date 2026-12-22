[← Lecture 22 Notes](21-lecture-22-notes.md) · [Contents](00-contents.md) · [Lecture 24 Notes →](23-lecture-24-notes.md)

---

# Lecture 23 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p97" href="pdf/MIT8_321F17_lec23.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 97]</sup></a> <sup>Lecture 23 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-23-nov-29-2017"></a>Lecture 23 (Nov. 29, 2017)

<a id="01-23-1-consequences-of-time-reversal-symmetry"></a>

## 23.1 Consequences of Time Reversal Symmetry

**23.1.1 Spinless Particles**

<a id="theorem-5"></a>**Theorem 5.** _Consider a system of spinless particles. Suppose that_ $`H`$ _is time-reversal invariant, and that there exists a non-degenerate energy eigenket_ $`| n \rangle`$_. The corresponding energy eigenfunction can be chosen to be real._

<a id="theorem-5-proof"></a>_Proof._ Because $`| n \rangle`$ is an energy eigenket, we have

<a id="eq-23.1"></a>

```math
H | n \rangle = E_{n} | n \rangle . \qquad \text{(23.1)}
```

Because time reversal is a symmetry, we then have

<a id="eq-23.2"></a>

```math
H ( \theta | n \rangle ) = \theta H | n \rangle = E_{n} ( \theta | n \rangle ) , \qquad \text{(23.2)}
```

which implies

<a id="eq-23.3"></a>

```math
| n \rangle = \eta \theta | n \rangle \qquad \text{(23.3)}
```

for some phase $`\eta`$, because $`| n \rangle`$ is non-degenerate. The corresponding wavefunction is then

<a id="eq-23.4"></a>

```math
\psi_{n} ( x ) = \langle x | n \rangle = \eta \langle x | \theta | n \rangle = \eta \psi_{n}^{*} ( x ) . \qquad \text{(23.4)}
```

We can then make the redefinition $`\tilde{\psi}_{n} ( x ) = \eta^{- 1 / 2} \psi_{n} ( x )`$ in order to get a real wavefunction. This completes the proof.

**23.1.2 No Conservation Law**

There is no conservation law associated with time reversal. Even though $`[ \theta ,H ] = 0`$, there is no concept of a time reversal quantum number. Despite the fact that $`\theta`$ commutes with the Hamiltonian, we find that

<a id="eq-23.5"></a>

```math
\theta U ( t,t_{0} ) \neq U ( t,t_{0} ) \theta , \qquad \text{(23.5)}
```

where $`U ( t,t_{0} )`$ is the time-evolution operator. For example, suppose that we consider an energy eigenstate,

<a id="eq-23.6"></a>

```math
H | \psi \rangle = E | \psi \rangle . \qquad \text{(23.6)}
```

Then,

<a id="eq-23.7"></a>

```math
| \psi ( t ) \rangle = e^{- iEt/ \hbar} | \psi ( 0 ) \rangle , \qquad \text{(23.7)}
```

while

<a id="eq-23.8"></a>

```math
\theta | \psi ( t ) \rangle = e^{iEt/ \hbar} | \psi ( 0 ) \rangle \neq | \psi ( t ) \rangle . \qquad \text{(23.8)}
```

Thus, $`\theta | \psi \rangle = | \psi \rangle`$ is not preserved under time evolution.

**23.1.3 Kramer’s Rule for Half-Integer Spin**

<a id="theorem-6"></a>**Theorem 6** (Kramer’s Rule)**.** _Time-reversal symmetry implies a two-fold degeneracy all energy eigenstates._

<div align="right"><a href="pdf/MIT8_321F17_lec23.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 97]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p98" href="pdf/MIT8_321F17_lec23.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 98]</sup></a> <sup>Lecture 23 8.321 Quantum Theory I, Fall 2017</sup>

<a id="theorem-6-proof"></a>_Proof._ Suppose we have an energy eigenket $`| n \rangle`$,

<a id="eq-23.9"></a>

```math
H | n \rangle = E_{n} | n \rangle . \qquad \text{(23.9)}
```

If time-reversal is a symmetry, then $`\theta | n \rangle`$ has the same energy $`E_{n}`$. Suppose that

<a id="eq-23.10"></a>

```math
\theta | n \rangle = e^{i\delta} | n \rangle . \qquad \text{(23.10)}
```

Then,

<a id="eq-23.11"></a>

```math
\begin{aligned} \theta^{2} | n \rangle &= \theta \left( e^{i\delta} | n \rangle \right) \\ &= e^{- i\delta} \theta | n \rangle \\ &= e^{- i\delta} e^{i\delta} | n \rangle \\ &= | n \rangle . \end{aligned} \qquad \text{(23.11)}
```

However, for half-integer spin, we have seen that $`\theta^{2} = - 𝟙`$, so this is a contradiction. Thus, $`\theta | n \rangle`$ must be a distinct state from $`| n \rangle`$. Thus, we get a two-fold degeneracy for all energy eigenstates. There may be additional degeneracy, but all states will come in pairs in this way.

<a id="02-23-2-uses-of-symmetry-in-solving-the-schrodinger-equation"></a>

## 23.2 Uses of Symmetry in Solving the Schrödinger Equation

**23.2.1 Symmetric Double-Well Potential**

Consider some symmetric double-well potential $`V ( x )`$ and Hamiltonian

<a id="eq-23.12"></a>

```math
H = \frac{p^{2}}{2 m} + V ( x ) . \qquad \text{(23.12)}
```

By definition, we have $`V ( x ) = V ( - x )`$, because the potential is symmetric.

This Hamiltonian is invariant under both $`\Pi`$ and $`\theta`$. The eigenfunctions can thus be chosen to be real (from time-reversal invariance) and either even or odd under $`x \to - x`$ (from parity invariance). We can argue that the ground state $`\psi_{0} ( x )`$ must be symmetric under $`x \to - x`$ (specifically, it has no nodes); furthermore, it is physically apparent that the ground state should be peaked near the bottom of each well. To see the first point, imagine that the ground state were antisymmetric; in this case, we must have $`\psi`$(0) = 0. The squared slope of the wavefunction gives the contribution to the kinetic energy. We can then cut the ground state apart at $`x = 0`$, negate one side, and then glue the halves back together to give a symmetric function (with a small amount of smoothing at the origin to make the new wavefunction continuously differentiable). The resulting wavefunction has the same potential energy as the supposed ground state wavefunction, but has a smaller slope at the origin, meaning it has lower energy than the ground state, which is a contradiction. Using this approach repeatedly, we can argue that the ground state has no nodes.

What can we say about the first excited state $`\psi_{1} ( x )`$? Note that if we try to construct another wavefunction with zero nodes, it will not be orthogonal to the ground state. The next-lowest energy state will have the fewest nodes possible, from the argument above, and so we thus expect the first excited state to be antisymmetric with a single node.

Classically, a particle moving in such a potential will oscillate around the bottom of one of the two wells; it must choose a particular well to reside in. This is a classical example of what is called a _spontaneously broken symmetry_.

<div align="right"><a href="pdf/MIT8_321F17_lec23.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 98]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p99" href="pdf/MIT8_321F17_lec23.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 99]</sup></a> <sup>Lecture 23 8.321 Quantum Theory I, Fall 2017</sup>

**23.2.2 3D Particle in a Spherically Symmetric Potential**

Consider a 3D Hamiltonian

<a id="eq-23.13"></a>

```math
H = -\frac{\hbar^2}{2m} \nabla^2 + V(r) \,. \qquad \text{(23.13)}
```

The spin decouples from the orbital angular momentum, and so we will ignore spin for now. We see that $`[ \boldsymbol{L} ,H ] = 0`$, because $`[ \boldsymbol{J} ,H ] = 0`$ and $`[ \boldsymbol{S} ,H ] = 0`$. We can then choose the energy eigenstates to be eigenstates of $`\boldsymbol{L}^{2}`$ and $`L_{z}`$. We then label the energy eigenstates by $`| n,\ell ,m \rangle`$, where $`\ell`$ and $`m`$ specify the eigenvalues of $`\boldsymbol{L}^{2}`$ and $`L_{z}`$, respectively. The wavefunction can then be written in the form

<a id="eq-23.14"></a>

```math
\psi_{n,\ell ,m} ( \boldsymbol{x} ) = \langle \boldsymbol{x} | n,\ell ,m \rangle = R_{n,\ell} ( r ) Y_{\ell ,m} ( \theta ,\phi ) . \qquad \text{(23.14)}
```

That is, the radial and angular parts of the wavefunction factorize. We will see the details of this in a moment.

In polar coordinates, we can write

<a id="eq-23.15"></a>

```math
\begin{aligned} -\nabla^{2} &= - \frac{1}{r^{2}} \frac{\partial}{\partial r} \left( r^{2} \frac{\partial}{\partial r} \right) + \frac{\boldsymbol{L}^{2}}{r^{2}} \\ &= - \left( \frac{\partial^{2}}{\partial r^{2}} + \frac{2}{r} \frac{\partial}{\partial r} \right) + \frac{\boldsymbol{L}^{2}}{r^{2}} . \end{aligned} \qquad \text{(23.15)}
```

Thus, the Hamiltonian acts as

<a id="eq-23.16"></a>

```math
\begin{aligned} HR_{n,\ell} ( r ) Y_{\ell ,m} ( \theta ,\phi ) &= \left[ - \frac{\hbar^{2}}{2 m} \frac{d}{d r} \left( r^{2} \frac{d R_{n,\ell}}{d r} \right) + \frac{\hbar^{2} \ell ( \ell + 1 )}{2 mr^{2}} R_{n,\ell} + V ( r ) R_{n,\ell} \right] Y_{\ell ,m} \\ &= E_{n} R_{n,\ell} Y_{\ell ,m} . \end{aligned} \qquad \text{(23.16)}
```

We can cancel $`Y_{\ell ,m}`$ from both sides of this equation, and it becomes an ordinary differential equation for $`R_{n,\ell} ( r )`$.

From the requirement that $`\langle n,\ell ,m | n,\ell ,m \rangle = 1`$, we have

<a id="eq-23.17"></a>

```math
\int_{0}^{\infty} d rr^{2} R_{n,\ell}^{*} ( r ) R_{n,\ell} ( r ) \underbrace{\int \text{ dΩ } Y_{\ell ,m}^{*} ( \theta ,\phi ) Y_{\ell ,m} ( \theta ,\phi )}_{1} = 1 , \qquad \text{(23.17)}
```

giving

<a id="eq-23.18"></a>

```math
\int_{0}^{\infty} d rr^{2} R_{n,\ell}^{*} ( r ) R_{n,\ell} ( r ) = 1 . \qquad \text{(23.18)}
```

We can understand this ODE more easily by making the change of variables

<a id="eq-23.19"></a>

```math
R_{n,\ell} ( r ) = \frac{u_{n,\ell} ( r )}{r} . \qquad \text{(23.19)}
```

The radial equation then becomes

<a id="eq-23.20"></a>

```math
- \frac{\hbar^{2}}{2 m} \frac{d^{2} u_{n,\ell}}{d r^{2}} + V_{\text{ eff }} ( r ) u_{n,\ell} = E_{n} u_{n,\ell} , \qquad \text{(23.20)}
```

where

<a id="eq-23.21"></a>

```math
V_{\text{ eff }} ( r ) = V ( r ) + \frac{\hbar^{2} \ell ( \ell + 1 )}{2 mr^{2}} \qquad \text{(23.21)}
```

and

<a id="eq-23.22"></a>

```math
\int_{0}^{\infty} d r | u_{n,\ell} ( r ) |^{2} = 1 . \qquad \text{(23.22)}
```

This effective potential has a local minimum (for sufficiently non-singular potentials $`V ( r )`$), which serves to localize the energy eigenfunctions.

<a id="03-23-3-approximation-methods"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p100" href="pdf/MIT8_321F17_lec23.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 100]</sup></a> <sup>Lecture 23 8.321 Quantum Theory I, Fall 2017</sup>

## 23.3 Approximation Methods

**23.3.1 Time-Independent Perturbation Theory**

Suppose that we have a Hamiltonian of the form

<a id="eq-23.23"></a>

```math
H = H_{0} + V, \qquad \text{(23.23)}
```

where $`H_{0}`$ is a Hamiltonian with known spectrum and $`V`$ is small. We can try to find the energy eigenstates and corresponding energy eigenvalues of the full Hamiltonian by treating $`V`$ as a perturbation, and writing these quantities as a systematic power series in $`V`$.

As a formal bookkeeping device, let’s introduce a parameter $`\lambda`$, and write

<a id="eq-23.24"></a>

```math
H = H_{0} + \lambda V. \qquad \text{(23.24)}
```

We will then expand in powers of $`\lambda`$ (ultimately, we are interested in $`\lambda = 1`$, so we will set it to be so at the end). Choose an orthonormal energy eigenbasis of $`H_{0}`$,

<a id="eq-23.25"></a>

```math
H_{0} | n_{0} \rangle = E_{n, 0} | n_{0} \rangle , \quad \langle m_{0} | n_{0} \rangle = \delta_{m_{0} ,n_{0}} . \qquad \text{(23.25)}
```

We then assume we can expand the energy eigenstates of $`H`$ in the form

<a id="eq-23.26"></a>

```math
| n \rangle = | n_{0} \rangle + \lambda | n_{1} \rangle + \lambda^{2} | n_{2} \rangle + \cdots , \qquad \text{(23.26)}
```

and the corresponding energy eigenvalues in the form

<a id="eq-23.27"></a>

```math
E_{n} = E_{n, 0} + \lambda E_{n, 1} + \lambda^{2} E_{n, 2} + \cdots . \qquad \text{(23.27)}
```

If we plug these expansions into the Schrödinger equation, $`H | n \rangle = E_{n} | n \rangle`$, we will get an infinite number of equations from matching the two sides order by order in $`\lambda`$. Explicitly, we have

<a id="eq-23.28"></a>

```math
( H_{0} + \lambda V ) ( | n_{0} \rangle + \lambda | n_{1} \rangle + \cdots ) = ( E_{n, 0} + \lambda E_{n, 1} + \cdots ) ( | n_{0} \rangle + \lambda | n_{1} \rangle + \cdots ) . \qquad \text{(23.28)}
```


---

[← Lecture 22 Notes](21-lecture-22-notes.md) · [Contents](00-contents.md) · [Lecture 24 Notes →](23-lecture-24-notes.md)
