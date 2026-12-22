<!-- pdf2md:added -->
[← Lecture 16 Notes](19a-lecture-16-notes.md) · [Contents](00-contents.md) · [Lecture 17: transcript](20-lecture-17-chiral-and-majorana-spinors.md) · [Lecture 18 Notes →](21a-lecture-18-notes.md)

---

# Lecture 17 Notes

<sup>Lecture 17 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=pWq8blw9Nhc), the text between them is rewritten from the [transcript](20-lecture-17-chiral-and-majorana-spinors.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-17-apr-10-2023"></a>Lecture 17 (Apr. 10, 2023)

_Chiral and Majorana spinors: the chiral representation, $`\gamma^{5}`$ and the chiral projections for any choice of gamma matrices, Lorentz transformation of chiral spinors, chiral symmetry of the massless theory; real gamma matrices and Majorana spinors, the Majorana condition for any choice of gamma matrices and its compatibility with Lorentz transformations; first remarks on discrete symmetries._

<a id="s-17-1"></a>

## 17.1 Recap: How a Dirac Spinor Transforms

<sup>[▶ 0:10](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=10s)</sup>

Today we start a new topic: chiral and Majorana fermions. Remember that under a Lorentz transformation $`\Lambda`$ the Dirac spinor field transforms as

<a id="eq-17.1"></a>

```math
\psi' ( x' ) = S ( \Lambda ) \, \psi ( x ) , \qquad x' = \Lambda x , \qquad \text{(17.1)}
```

where

<a id="eq-17.2"></a>

```math
S ( \Lambda ) = \exp \left[ - \frac{i}{2} \omega_{\mu \nu} \Sigma^{\mu \nu} \right] , \qquad \Sigma^{\mu \nu} = \frac{i}{4} [ \gamma^{\mu} , \gamma^{\nu} ] . \qquad \text{(17.2)}
```

When we derived the Dirac equation, we showed that it requires $`\psi`$ to have four components, and then that the equation is covariant if $`\psi`$ transforms in this way. A natural question is whether one can restrict to a smaller part, a subset of $`\psi`$, that still has a well-defined Lorentz transformation: do we actually need four complex components for that?

The answer turns out to be no. The four complex components can be reduced, and there are two ways to do it. One is called a **chiral fermion**, the other a **Majorana fermion**.

<a id="s-17-2"></a>

## 17.2 Chiral Fermions

<sup>[▶ 3:02](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=182s)</sup>

**17.2.1 The Chiral Representation**

We first look at a specific representation of the gamma matrices, different from the one used so far:

<a id="eq-17.3"></a>

```math
\gamma^{0} = \begin{pmatrix} 0 & i \\ i & 0 \end{pmatrix} , \qquad \gamma^{i} = \begin{pmatrix} 0 & - i \sigma^{i} \\ i \sigma^{i} & 0 \end{pmatrix} . \qquad \text{(17.3)}
```

On the board this choice is marked with a star, $`( * )`$. Each entry is a $`2 \times 2`$ block, and the small $`\sigma^{i}`$ are always the Pauli matrices. Working out the commutators, one finds for the $`\Sigma^{0 i}`$, which correspond to the boosts, and for the $`\Sigma^{ij}`$

<a id="eq-17.4"></a>

```math
\Sigma^{0 i} = - \frac{i}{2} \begin{pmatrix} \sigma^{i} & 0 \\ 0 & - \sigma^{i} \end{pmatrix} , \qquad \Sigma^{ij} = - \frac{1}{2} \epsilon^{ijk} \begin{pmatrix} \sigma^{k} & 0 \\ 0 & \sigma^{k} \end{pmatrix} . \qquad \text{(17.4)}
```

What we observe is that they are block diagonal. If all the $`\Sigma^{\mu \nu}`$ are block diagonal, then $`S ( \Lambda )`$ is block diagonal too. This means that the upper two components and the lower two components of $`\psi`$ do not transform into each other; they only transform within themselves. So we write

<a id="eq-17.5"></a>

```math
\psi ( x ) = \begin{pmatrix} \psi_{L} \\ \psi_{R} \end{pmatrix} , \qquad \text{(17.5)}
```

denoting the upper two components by $`\psi_{L}`$ and the lower two by $`\psi_{R}`$; each of $`\psi_{L , R}`$ is a two-component complex vector. Under $`S ( \Lambda )`$, $`\psi_{L}`$ and $`\psi_{R}`$ do not mix. Each of them has a well-defined Lorentz transformation as a smaller unit. So

**Lorentz covariance only requires two-component spinors.** Just by the Lorentz transformation itself, one does not need four components.

From the questions: we had to go to four components because there is no two-component representation of the gamma matrices; to write down the algebra of the gamma matrices one needs four components. But that statement is not about the Lorentz transformation.

**17.2.2 It Is the Mass That Requires Four Components**

<sup>[▶ 9:10](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=550s)</sup>

In fact we knew this all along. The hint from before is the massless case: we already said that for $`m = 0`$ the Dirac equation reduces to equations for two components, that two components are enough there, and that the equation is covariant. Massless particles must also be able to transform under Lorentz transformations. So the massless case only requires two components, and since the massless case must also be Lorentz covariant, Lorentz symmetry by itself should only require two components.

It is therefore not Lorentz covariance that requires the Dirac theory to have four components. **It is the mass, $`m \neq 0`$, that requires four components**: to describe a massive particle one must have four components. The mass is the key.

**17.2.3 The Matrix $`\gamma^{5}`$**

<sup>[▶ 11:40](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=700s)</sup>

We have shown that for the particular choice [(17.3)](#eq-17.3) of gamma matrices $`\psi`$ transforms block diagonally. For a different choice of gamma matrices this will not hold. Can we then still reduce $`\psi`$ to smaller components? The answer should still be yes, because all representations of the gamma matrices are equivalent: if it can be done for this choice, it can be done for any choice. This property should exist for all choices of $`\gamma`$-matrices. Only, for other choices, separating $`\psi`$ into $`\psi_{L}`$ and $`\psi_{R}`$ is more subtle: they are no longer simply the upper two and the lower two components.

We do not need much work if we find the right trick. The beautiful trick, which works for any choice of gamma matrices, is to introduce the following object:

<a id="eq-17.6"></a>

```math
\gamma^{5} \equiv i \gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} , \qquad \text{(17.6)}
```

the product of all the gamma matrices together, with a factor of $`i`$. It has the properties

<a id="eq-17.7"></a>

```math
( \gamma^{5} )^{\dagger} = \gamma^{5} , \qquad ( \gamma^{5} )^{2} = 1 , \qquad \{ \gamma^{5} , \gamma^{\mu} \} = 0 , \qquad \text{(17.7)}
```

<a id="eq-17.8"></a>

```math
\operatorname{Tr} \gamma^{5} = 0 . \qquad \text{(17.8)}
```

- The $`i`$ in [(17.6)](#eq-17.6) is there so that $`\gamma^{5}`$ is Hermitian; one needs the $`i`$ for this to be true.
- $`( \gamma^{5} )^{2} = 1`$ is easy to understand: when $`\gamma^{5}`$ is multiplied by itself, each gamma matrix meets itself, and the square of a gamma matrix is either $`1`$ or $`- 1`$. So the result can only be $`1`$ or $`- 1`$; with this choice of $`i`$ it turns out to be $`1`$.
- $`\gamma^{5}`$ anticommutes with every $`\gamma^{\mu}`$, $`\mu = 0 , \ldots , 3`$. This can be seen at once from [(17.6)](#eq-17.6), because gamma matrices with different indices anticommute. $`\gamma^{5}`$ runs over all four gamma matrices; when a given $`\gamma^{\mu}`$ is moved through it, the one factor that is the same as $`\gamma^{\mu}`$ commutes with it, and the three others each give a minus sign.
- That $`\gamma^{5}`$ has zero trace is left as an exercise, similar to the ones already done in the homework ([problem set 9](55-problem-set-9.md), problem 1, asks for all four properties).

From these properties we can say the following about $`\gamma^{5}`$:

1. **Its eigenvalues are $`\pm 1`$.** Since $`\gamma^{5}`$ is Hermitian, its eigenvalues are all real, and since $`( \gamma^{5} )^{2} = 1`$, each of them is either $`+ 1`$ or $`- 1`$.
2. **Each eigenspace is two-dimensional.** Since $`\gamma^{5}`$ is traceless, the number of eigenvalues $`+ 1`$ and the number of eigenvalues $`- 1`$ must be the same; otherwise they would not cancel. There are four eigenvalues, so two are $`+ 1`$ and two are $`- 1`$.

**17.2.4 The Chiral Projections**

<sup>[▶ 16:57](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=1017s)</sup>

We can therefore introduce projectors onto the eigenspace with eigenvalue $`+ 1`$ and onto the eigenspace with eigenvalue $`- 1`$. For historical reasons they are called

<a id="eq-17.9"></a>

```math
P_{L} = \frac{1 + \gamma^{5}}{2} , \qquad P_{R} = \frac{1 - \gamma^{5}}{2} . \qquad \text{(17.9)}
```

$`P_{L}`$ projects onto the eigenspace with eigenvalue $`+ 1`$, and $`P_{R}`$ onto the one with $`- 1`$. One can check (it takes a second) that they really are projectors:

<a id="eq-17.10"></a>

```math
P_{L}^{2} = P_{L} , \qquad P_{R}^{2} = P_{R} , \qquad P_{L} P_{R} = 0 , \qquad P_{L} + P_{R} = 1 . \qquad \text{(17.10)}
```

(The first two were at first written as $`P_{L}^{2} = P_{R}^{2} = 1`$; a student pointed it out and the board was corrected.) Now we introduce the projections of $`\psi`$,

<a id="eq-17.11"></a>

```math
\psi_{L} \equiv P_{L} \psi , \qquad \psi_{R} \equiv P_{R} \psi , \qquad \text{(17.11)}
```

and from the definition one easily sees that

<a id="eq-17.12"></a>

```math
\gamma^{5} \psi_{L} = \psi_{L} , \qquad \gamma^{5} \psi_{R} = - \psi_{R} . \qquad \text{(17.12)}
```

They are indeed in the eigenspaces of $`\gamma^{5}`$ with eigenvalues $`\pm 1`$. These $`\psi_{L}`$ and $`\psi_{R}`$ are now defined for any choice of gamma matrices. Each of $`\psi_{L , R}`$ has two independent complex components. They are called **chiral spinors**, sometimes also **Weyl spinors**, and they are the analog, for a general choice of gamma matrices, of the $`\psi_{L}`$ and $`\psi_{R}`$ of [(17.5)](#eq-17.5).

Note that here $`\psi_{L}`$ and $`\psi_{R}`$ are still four-component spinors: each has four complex components, of which only two are independent.

**17.2.5 Lorentz Transformation of Chiral Spinors**

<sup>[▶ 21:30](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=1290s)</sup>

The claim is that $`\psi_{L}`$ and $`\psi_{R}`$ defined in this way transform among themselves under Lorentz transformations and do not mix with each other. This is easy to check. First,

<a id="eq-17.13"></a>

```math
[ \gamma^{5} , \Sigma^{\mu \nu} ] = 0 , \qquad \text{(17.13)}
```

because $`\gamma^{5}`$ anticommutes with every $`\gamma^{\mu}`$, and $`\Sigma^{\mu \nu}`$ is built from products of two gamma matrices: an even number. Since $`S ( \Lambda )`$ is generated by the $`\Sigma^{\mu \nu}`$,

<a id="eq-17.14"></a>

```math
[ \gamma^{5} , S ( \Lambda ) ] = 0 . \qquad \text{(17.14)}
```

So a transformation by $`S`$ does not change the eigenvalue of $`\gamma^{5}`$:

<a id="eq-17.15"></a>

```math
\psi_{L}' = S ( \Lambda ) \, \psi_{L} , \qquad \gamma^{5} \psi_{L}' = \psi_{L}' , \qquad \text{(17.15)}
```

$`\psi_{L}'`$ is still within the same space, and similarly for $`\psi_{R}`$. Because $`\gamma^{5}`$ commutes with the Lorentz transformations, the two eigenspaces transform separately from each other.

The particular choice [(17.3)](#eq-17.3) of gamma matrices is called the **chiral representation**, because in it things simplify: the chiral spinors are just the upper two and the lower two components. One can check, by working it out, that in this representation

<a id="eq-17.16"></a>

```math
\gamma^{5} = \begin{pmatrix} 1 & 0 \\ 0 & - 1 \end{pmatrix} , \qquad \text{(17.16)}
```

which is why that case is so simple. In other representations $`\gamma^{5}`$ can be more complicated.

From the questions: another way to proceed would be to find the matrix under which an arbitrary representation is equivalent to the chiral representation. One can do that. The representations are related by a similarity transformation (not necessarily a unitary one), and $`\gamma^{5}`$ in another representation is related to [(17.16)](#eq-17.16) by the same similarity transformation. Here things are simple enough that this language is not needed; we will use it for the Majorana spinors in [Section 17.3](#s-17-3).

**17.2.6 The Dirac Lagrangian in the Chiral Representation**

<sup>[▶ 26:36](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=1596s)</sup>

Let us go back to the chiral representation and write the Dirac Lagrangian density in terms of $`\psi_{L}`$ and $`\psi_{R}`$. In the chiral representation [(17.3)](#eq-17.3), with $`\psi`$ written in two-component form as in [(17.5)](#eq-17.5),

<a id="eq-17.17"></a>

```math
\begin{aligned} \mathcal{L} &= - i \bar{\psi} ( \gamma^{\mu} \partial_{\mu} - m ) \psi \\ &= i \psi_{L}^{\dagger} ( \partial_{0} + \sigma^{i} \partial_{i} ) \psi_{L} + i \psi_{R}^{\dagger} ( \partial_{0} - \sigma^{i} \partial_{i} ) \psi_{R} - m ( \psi_{L}^{\dagger} \psi_{R} + \psi_{R}^{\dagger} \psi_{L} ) . \end{aligned} \qquad \text{(17.17)}
```

The $`\sigma^{i}`$ here are just the ordinary Pauli matrices.

> [!NOTE]
> **Note by Claude.** The board has $`i \sigma^{i} \partial_{i}`$ in both brackets, $`( \partial_{0} + i \sigma^{i} \partial_{i} )`$ and $`( \partial_{0} - i \sigma^{i} \partial_{i} )`$, and the lecturer says "plus $`i`$ sigma $`i`$". Multiplying out with [(17.3)](#eq-17.3) and $`\bar{\psi} = \psi^{\dagger} \gamma^{0}`$, one has $`\gamma^{0} \gamma^{0} = - 1`$ and $`\gamma^{0} \gamma^{i} = \begin{pmatrix} - \sigma^{i} & 0 \\ 0 & \sigma^{i} \end{pmatrix}`$, which gives the brackets without the $`i`$; with it the $`\sigma^{i}`$ terms would not be real. The solutions of [problem set 9](56-problem-set-9-solutions.md) (problems 3(c) and 4(b)) have the same form as the text: $`i \psi_{L}^{\dagger} \sigma^{\mu} \partial_{\mu} \psi_{L} + i \psi_{R}^{\dagger} \bar{\sigma}^{\mu} \partial_{\mu} \psi_{R} - m ( \psi_{L}^{\dagger} \psi_{R} + \psi_{R}^{\dagger} \psi_{L} )`$ with $`\sigma^{\mu} = ( 1 , \vec{\sigma} )`$ and $`\bar{\sigma}^{\mu} = ( 1 , - \vec{\sigma} )`$, the notation of [problem set 10](57-problem-set-10.md). The sign in front of the mass term is smudged on the board and cannot be read; $`- m`$ is what the multiplication gives and what the solutions have.

The feature to notice is that the kinetic terms contain no cross term between $`\psi_{L}`$ and $`\psi_{R}`$; it is the mass term that couples them together. This behavior is general: the Lagrangian can be written in terms of $`\psi_{L}`$ and $`\psi_{R}`$ in an arbitrary representation, and the cross terms in the kinetic part vanish. But the particular form of the kinetic terms in [(17.17)](#eq-17.17), with the $`\sigma^{i}`$, only applies to the chiral representation.

A remark on notation, which came up in two questions. For a general choice of gamma matrices, where $`\psi_{L}`$ and $`\psi_{R}`$ are the four-component spinors of [(17.11)](#eq-17.11), one has $`\psi = \psi_{L} + \psi_{R}`$. (This was written next to the Lagrangian at first and then wiped off.) In the chiral representation we use the same symbols for the two-component objects: $`\psi_{L}`$ is the upper two components and $`\psi_{R}`$ the lower two. In that notation writing $`\psi`$ as their sum makes no sense; $`\psi`$ is the column [(17.5)](#eq-17.5).

So, **for $`m = 0`$ there is no coupling between $`\psi_{L}`$ and $`\psi_{R}`$.** One has a $`\psi_{L}`$ term and a $`\psi_{R}`$ term, and nothing else. This again reduces to our previous statement that a massless particle can be described by a two-component spinor.

**17.2.7 Chiral Symmetries**

<sup>[▶ 30:46](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=1846s)</sup>

There is something extra here, and something profound: when $`m = 0`$, so that there is no coupling between $`\psi_{L}`$ and $`\psi_{R}`$, the theory gets an extra symmetry. As we discussed earlier, the Dirac Lagrangian has a $`U ( 1 )`$ symmetry,

<a id="eq-17.18"></a>

```math
U ( 1 ) : \qquad \psi \to e^{i \alpha} \psi , \qquad \text{(17.18)}
```

under which it is invariant because $`\psi`$ is complex. Under this transformation $`\psi_{L}`$ and $`\psi_{R}`$ transform in the same way. But now, for $`m = 0`$, $`\psi_{L}`$ and $`\psi_{R}`$ are separate: each couples only to itself, and they can be transformed separately,

<a id="eq-17.19"></a>

```math
m = 0 : \qquad \psi_{L} \to e^{i \alpha_{L}} \psi_{L} , \qquad \psi_{R} \to e^{i \alpha_{R}} \psi_{R} . \qquad \text{(17.19)}
```

Instead of $`U ( 1 )`$ we now have $`U_{L} ( 1 ) \times U_{R} ( 1 )`$. These are called **chiral symmetries**, because they transform the left and the right separately.

Symmetries are among the most important aspects of physics, and chiral symmetry has very important effects in particle physics. An example is the pions: without going into detail, the pions essentially come from the chiral symmetries; without the chiral symmetries there would be no pions. For understanding how this comes about there was a Nobel Prize to Nambu a number of years ago, and our colleague Goldstone also made a very important contribution to it. Another interesting thing about chiral symmetry: a massless Lagrangian can have the symmetry at the classical level, the level of the Lagrangian, but once the theory is quantized one may find that the symmetry goes away. It can become anomalous: present at the classical level but not at the quantum level. That too plays a very important role in particle physics. Chiral symmetry is also important in many condensed matter systems, such as liquid helium.

The symmetries can also be written for a general choice of $`\gamma`$, now in the four-component notation:

<a id="eq-17.20"></a>

```math
\psi \to e^{i \alpha} \psi , \qquad \psi \to e^{i \tilde{\alpha} \gamma^{5}} \psi . \qquad \text{(17.20)}
```

The first is the previous symmetry, under which $`\psi_{L}`$ and $`\psi_{R}`$ transform in the same way. The second is the new one, with $`\gamma^{5}`$ in the exponent; $`\tilde{\alpha}`$ is just another constant. To see that [(17.20)](#eq-17.20) is equivalent to [(17.19)](#eq-17.19), rewrite the two transformations of [(17.19)](#eq-17.19) as one in which $`\psi_{L}`$ and $`\psi_{R}`$ transform with the same phase and one in which they transform with opposite phases. Under the second transformation of [(17.20)](#eq-17.20) they do transform oppositely, $`\psi_{L} \to e^{i \tilde{\alpha}} \psi_{L}`$ and $`\psi_{R} \to e^{- i \tilde{\alpha}} \psi_{R}`$, because they have opposite eigenvalues of $`\gamma^{5}`$.

> [!NOTE]
> **Note by Claude.** The relation between the parameters is not written on the board. Doing both transformations of [(17.20)](#eq-17.20) and using [(17.12)](#eq-17.12) gives $`\psi_{L} \to e^{i ( \alpha + \tilde{\alpha} )} \psi_{L}`$ and $`\psi_{R} \to e^{i ( \alpha - \tilde{\alpha} )} \psi_{R}`$, so $`\alpha_{L} = \alpha + \tilde{\alpha}`$ and $`\alpha_{R} = \alpha - \tilde{\alpha}`$.

From the questions:

- Why $`\gamma^{5}`$ and not $`\gamma^{4}`$? The reason is historical. People often like to go to Euclidean space, where $`\gamma^{0}`$ is continued to a $`\gamma^{4}`$; the name $`\gamma^{4}`$ is reserved for that, and $`\gamma^{5}`$ is the next one.
- Is there a physical reason why the massless case is special? The massless case is always special, and in physics it normally has a much richer structure than the massive one. Mathematically, the representations of the Lorentz group are very different in the two cases. A massless vector field, the photon of the Maxwell field, has two polarizations; a massive vector has three. For fermions it is the same: a massive fermion has four complex components, a massless one two. What happens for a very small mass is a very interesting question, and there are a lot of subtleties associated with it.
- $`\psi_{L}`$ and $`\psi_{R}`$ can certainly be treated as independent dynamical fields.
- $`L`$ and $`R`$ stand for left-handed and right-handed. Physically an electron contains both. For a massive particle the two are always coupled: $`\psi_{L}`$ turns into $`\psi_{R}`$ and $`\psi_{R}`$ into $`\psi_{L}`$ all the time, and one cannot really separate them. For a massless particle $`\psi_{L}`$ and $`\psi_{R}`$ are preserved: a massless particle is either $`\psi_{L}`$ or $`\psi_{R}`$, and its helicity is then either left-handed or right-handed. That is where the names come from.

<a id="s-17-3"></a>

## 17.3 Majorana Spinors

<sup>[▶ 40:59](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=2459s)</sup>

This concludes the discussion of chiral spinors; now we turn to Majorana spinors. Let us count real components:

- a Dirac spinor, which we have talked about so far, has four complex components: $`4 \times 2`$ real components;
- a chiral spinor has two complex components: $`2 \times 2`$ real components;
- a Majorana spinor, as we will argue, has $`4 \times 1`$: four independent real components.

**17.3.1 Real Gamma Matrices**

<sup>[▶ 43:26](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=2606s)</sup>

We follow a similar strategy as before to see whether four real components are possible: first try to find a special representation of the gamma matrices in which the spinor can be real, then generalize to any representation.

Look at the Dirac equation,

<a id="eq-17.21"></a>

```math
( \gamma^{\mu} \partial_{\mu} - m ) \psi = 0 , \qquad \text{(17.21)}
```

and ask whether a real spinor is compatible with it. Taking the complex conjugate of the equation turns $`\gamma^{\mu}`$ into $`\gamma^{\mu *}`$, so if $`\psi`$ is real it also has to satisfy

<a id="eq-17.22"></a>

```math
( \gamma^{\mu *} \partial_{\mu} - m ) \psi = 0 . \qquad \text{(17.22)}
```

In general $`\gamma^{\mu}`$ is complex, as for example in the chiral representation [(17.3)](#eq-17.3). Then the two equations are not compatible, and $`\psi`$ cannot be real. It is as simple as that. But there is a way out: the question is whether there exists a representation of the gamma matrices with

<a id="eq-17.23"></a>

```math
( \gamma^{\mu} )^{*} = \gamma^{\mu} . \qquad \text{(17.23)}
```

If the $`\gamma^{\mu}`$ are real, [(17.21)](#eq-17.21) and [(17.22)](#eq-17.22) become the same equation, and a real $`\psi`$ is compatible with the Dirac equation.

Finding such a representation is a matter of trial and error. It turns out that one exists (how Majorana originally found it, the lecturer does not know); here is the answer:

<a id="eq-17.24"></a>

```math
\gamma^{0} = \begin{pmatrix} 0 & i \sigma^{2} \\ i \sigma^{2} & 0 \end{pmatrix} , \quad \gamma^{1} = \begin{pmatrix} \sigma^{1} & 0 \\ 0 & \sigma^{1} \end{pmatrix} , \quad \gamma^{2} = \begin{pmatrix} 0 & - i \sigma^{2} \\ i \sigma^{2} & 0 \end{pmatrix} , \quad \gamma^{3} = \begin{pmatrix} \sigma^{3} & 0 \\ 0 & \sigma^{3} \end{pmatrix} . \qquad \text{(17.24)}
```

Each of these four matrices is real, because $`\sigma^{2}`$ is pure imaginary and $`\sigma^{1}`$, $`\sigma^{3}`$ are real. One can check that they satisfy the algebra of the gamma matrices: they anticommute with each other, $`\gamma^{1}`$, $`\gamma^{2}`$, $`\gamma^{3}`$ square to $`1`$ and $`\gamma^{0}`$ squares to $`- 1`$.

**17.3.2 Lorentz Transformation of a Real Spinor**

<sup>[▶ 48:18](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=2898s)</sup>

Being compatible with the Dirac equation is not enough; a real spinor must also be compatible with the Lorentz transformation. With real $`\gamma^{\mu}`$ the commutator $`[ \gamma^{\mu} , \gamma^{\nu} ]`$ is also real, so $`\Sigma^{\mu \nu} = \tfrac{i}{4} [ \gamma^{\mu} , \gamma^{\nu} ]`$ is pure imaginary, and then $`S ( \Lambda ) = e^{- \frac{i}{2} \omega_{\mu \nu} \Sigma^{\mu \nu}}`$ is real. That is all we need: if $`\psi`$ is real, then after a Lorentz transformation

<a id="eq-17.25"></a>

```math
\psi \to S ( \Lambda ) \, \psi \quad \text{remains real.} \qquad \text{(17.25)}
```

Had this not been compatible with Lorentz transformations, we would have been finished.

Such a spinor is called a **Majorana spinor**. It has four real components. It can be quantized, which is left as an exercise ([problem set 10](57-problem-set-10.md)). One then finds that the fermion is its own antiparticle, whereas a Dirac spinor has a particle and an antiparticle. The Majorana spinor is the analog, for spinors, of the real scalar field.

**17.3.3 Majorana and Majorana Fermions**

<sup>[▶ 50:42](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=3042s)</sup>

This was discovered by Majorana in 1937. He was very young, 31 at the time: a brilliant physicist, a complete genius. His hometown was in Sicily. In 1938 he boarded a ship from Naples to Sicily and just disappeared from the ship, at the age of 32, never to be seen again. There are all kinds of stories about his disappearance (that he was killed by the Mafia, or that it was suicide), but nobody knows.

> [!NOTE]
> **Note by Claude.** The remarks at the head of [problem set 9](55-problem-set-9.md) tell the same story with the ship going from Palermo to Naples, and quote Fermi on Majorana.

Majorana spinors play a very important role in present-day physics. People suspect that the neutrino could be a Majorana spinor, and checking whether it is one is a forefront experimental program that has been pursued for many years. They are also important in condensed matter physics and in quantum information. In condensed matter there are only electrons, and a Majorana spinor is like half an electron: the electron has eight real components, the Majorana spinor only four. Precisely because it is, heuristically, half an electron, it has very stable topological properties that a single electron does not have. Engineering a Majorana spinor in a condensed matter system has become a Holy Grail, since with it one could achieve more stable quantum computation. During the last years there have been various experimental reports of Majorana spinors engineered in the lab; as far as the lecturer knows, none of them has been fully confirmed.

From the questions: we said that all choices of gamma matrices are equivalent, and [(17.24)](#eq-17.24) does not look equivalent to the others. It is; this is what we discuss next.

**17.3.4 The Majorana Condition for General $`\gamma^{\mu}`$**

<sup>[▶ 54:00](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=3240s)</sup>

We have chosen a very specific representation in which $`\psi`$ can be taken real. What about a general representation? The idea is similar to the case of the chiral spinor. In the chiral basis the chiral spinors are simply the upper and the lower components; in a general basis we had to introduce another structure to isolate $`\psi_{L}`$ and $`\psi_{R}`$, the nontrivial condition [(17.12)](#eq-17.12). The key now is to find the condition analogous to "$`\psi`$ is real" in a general basis. When $`\gamma^{\mu}`$ is complex one clearly cannot set $`\psi = \psi^{*}`$; that does not make sense. We have to find another equation that does essentially the same thing.

For this we use that any two choices of gamma matrices are equivalent up to a similarity transformation. Denote the matrices [(17.24)](#eq-17.24) by $`\gamma_{M}^{\mu}`$, the Majorana basis. Any choice $`\gamma^{\mu}`$ is related to $`\gamma_{M}^{\mu}`$ by a similarity transformation: there exists a matrix $`C`$ such that

<a id="eq-17.26"></a>

```math
C \gamma^{\mu} C^{- 1} = \gamma_{M}^{\mu} . \qquad \text{(17.26)}
```

$`C`$ relates the gamma matrices, but it also relates the spinors, since it is just a change of basis. The spinor $`\psi_{M}`$ in the Majorana basis, which is real, is related to the spinor $`\psi`$ in the $`\gamma^{\mu}`$ basis by

<a id="eq-17.27"></a>

```math
\psi_{M} = C \psi . \qquad \text{(17.27)}
```

Then

<a id="eq-17.28"></a>

```math
\psi_{M} = \psi_{M}^{*} \quad \Longrightarrow \quad C^{*} \psi^{*} = C \psi , \qquad \text{(17.28)}
```

that is,

<a id="eq-17.29"></a>

```math
\psi^{*} = B \psi , \qquad B = C^{- 1 *} C . \qquad \text{(17.29)}
```

This is the condition to impose in a general basis; it is called the **Majorana condition**. (On the board it is boxed and marked $`( * * )`$.) If one finds the transformation $`C`$ between the general $`\gamma^{\mu}`$ and $`\gamma_{M}^{\mu}`$, one can use it to find $`B`$, and with $`B`$ one can impose the condition.

**17.3.5 The Matrix $`B`$**

<sup>[▶ 58:53](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=3533s)</sup>

Here $`B`$ is expressed through $`C`$, but $`B`$ can be understood more directly. Since $`\gamma_{M}^{\mu}`$ is real, we can take the complex conjugate of [(17.26)](#eq-17.26):

<a id="eq-17.30"></a>

```math
\gamma_{M}^{\mu} = ( \gamma_{M}^{\mu} )^{*} \quad \Longrightarrow \quad C^{*} \gamma^{\mu *} C^{- 1 *} = C \gamma^{\mu} C^{- 1} . \qquad \text{(17.30)}
```

Bringing all the $`C`$'s to one side, the combination on the left of $`\gamma^{\mu}`$ becomes $`B`$ and the one on the right becomes $`B^{- 1}`$:

<a id="eq-17.31"></a>

```math
( \gamma^{\mu} )^{*} = B \gamma^{\mu} B^{- 1} . \qquad \text{(17.31)}
```

(Boxed on the board and marked $`( * * * )`$.) This makes sense: $`B`$ is the matrix that takes $`\gamma^{\mu}`$ to $`\gamma^{\mu *}`$.

From the questions: $`B`$ and $`C`$ are general nonsingular $`4 \times 4`$ matrices. Often they can be chosen to be unitary, but in principle they do not have to be.

**17.3.6 The Majorana Condition under Lorentz Transformations**

<sup>[▶ 1:00:39](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=3639s)</sup>

In the Majorana representation we showed that reality is compatible with Lorentz transformations. We still need to check that the Majorana condition [(17.29)](#eq-17.29) is compatible with $`S ( \Lambda )`$ in general. What this means is: if $`\psi`$ satisfies [(17.29)](#eq-17.29) and we make a Lorentz transformation, $`\psi' = S ( \Lambda ) \psi`$, then $`\psi'`$ should satisfy [(17.29)](#eq-17.29) as well,

<a id="eq-17.32"></a>

```math
( \psi' )^{*} = B \psi' . \qquad \text{(17.32)}
```

First, from [(17.31)](#eq-17.31),

<a id="eq-17.33"></a>

```math
B \, \Sigma^{\mu \nu} B^{- 1} = - ( \Sigma^{\mu \nu} )^{*} . \qquad \text{(17.33)}
```

This is obvious: $`B`$ takes each of the gamma matrices in $`\Sigma^{\mu \nu}`$ into its complex conjugate, and the minus sign comes from the $`i`$ in $`\Sigma^{\mu \nu}`$. Then

<a id="eq-17.34"></a>

```math
S^{*} ( \Lambda ) = e^{\frac{i}{2} \omega_{\mu \nu} ( \Sigma^{\mu \nu} )^{*}} = e^{- \frac{i}{2} \omega_{\mu \nu} ( B \Sigma^{\mu \nu} B^{- 1} )} = B \, S ( \Lambda ) \, B^{- 1} . \qquad \text{(17.34)}
```

In the second step we inserted [(17.33)](#eq-17.33). In the last step $`B`$ and $`B^{- 1}`$ are taken down from the exponent: when the exponential is expanded in a power series, $`B^{- 1}`$ and $`B`$ always cancel except for the first $`B`$ and the last $`B^{- 1}`$. We have used this trick many times. So we get a very nice relation: the complex conjugate of the Lorentz transformation matrix is again related to the matrix itself by $`B`$.

Now the check is immediate. Taking the complex conjugate of $`\psi' = S ( \Lambda ) \psi`$,

<a id="eq-17.35"></a>

```math
( \psi' )^{*} = S^{*} ( \Lambda ) \, \psi^{*} = B \, S ( \Lambda ) \, B^{- 1} B \psi = B \, S ( \Lambda ) \, \psi = B \psi' , \qquad \text{(17.35)}
```

which is precisely what we were trying to show.

**17.3.7 Example: The Majorana Condition in the Chiral Representation**

<sup>[▶ 1:06:48](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=4008s)</sup>

Let us give explicit examples of the matrix $`B`$. In the Majorana representation [(17.24)](#eq-17.24), $`B`$ is just the identity. For an example in another representation, take the chiral representation [(17.3)](#eq-17.3). Staring at it, one finds that

<a id="eq-17.36"></a>

```math
\gamma^{0} , \ \gamma^{1} , \ \gamma^{3} : \ \text{pure imaginary} , \qquad \gamma^{2} : \ \text{real} . \qquad \text{(17.36)}
```

A pure imaginary matrix goes into minus itself under complex conjugation; a real one goes back to itself. Now look at [(17.31)](#eq-17.31), bringing $`B^{- 1}`$ to the other side: $`\gamma^{\mu *} B = B \gamma^{\mu}`$. If $`\gamma^{\mu *} = - \gamma^{\mu}`$, this says that $`B`$ anticommutes with $`\gamma^{\mu}`$; if $`\gamma^{\mu}`$ is real, it says that $`B`$ commutes with $`\gamma^{\mu}`$. So in the chiral basis $`B`$ needs to anticommute with $`\gamma^{0}`$, $`\gamma^{1}`$, $`\gamma^{3}`$ and to commute with $`\gamma^{2}`$. In this case $`B`$ can only be

<a id="eq-17.37"></a>

```math
B = \gamma^{2} . \qquad \text{(17.37)}
```

Now we can work out the Majorana condition in this basis:

<a id="eq-17.38"></a>

```math
\psi^{*} = \gamma^{2} \psi , \qquad \gamma^{2} = \begin{pmatrix} 0 & - i \sigma^{2} \\ i \sigma^{2} & 0 \end{pmatrix} . \qquad \text{(17.38)}
```

In the chiral basis $`\psi`$ is written in terms of $`\psi_{L}`$ and $`\psi_{R}`$ as in [(17.5)](#eq-17.5), so the condition reads

<a id="eq-17.39"></a>

```math
\begin{pmatrix} \psi_{L}^{*} \\ \psi_{R}^{*} \end{pmatrix} = \gamma^{2} \begin{pmatrix} \psi_{L} \\ \psi_{R} \end{pmatrix} . \qquad \text{(17.39)}
```

This means that $`\psi_{L}`$ and $`\psi_{R}`$ are no longer independent of each other:

<a id="eq-17.40"></a>

```math
\psi_{L}^{*} = - i \sigma^{2} \psi_{R} \qquad \text{or} \qquad \psi_{R} = i \sigma^{2} \psi_{L}^{*} . \qquad \text{(17.40)}
```

$`\psi_{R}`$ can be expressed in terms of $`\psi_{L}`$, and $`\psi`$ has the form

<a id="eq-17.41"></a>

```math
\psi = \begin{pmatrix} \psi_{L} \\ i \sigma^{2} \psi_{L}^{*} \end{pmatrix} . \qquad \text{(17.41)}
```

This is the Majorana spinor in the chiral basis. One sees that there are only four independent real components, since $`\psi_{L}`$ has two complex components.

From the questions:

- $`\psi`$ and $`\psi^{*}`$ are not independent here because we are imposing [(17.38)](#eq-17.38): it is the Majorana condition that we want to impose in this basis.
- The Majorana condition does not depend on whether the particle is massless or massive.
- How should one think about handedness for a massless particle that is also Majorana? For a massless particle one does not have to think about $`\psi_{R}`$; the number of degrees of freedom is the same as for a massless chiral particle.

This concludes the discussion of Majorana spinors.

<a id="s-17-4"></a>

## 17.4 Discrete Symmetries

<sup>[▶ 1:13:17](https://www.youtube.com/watch?v=pWq8blw9Nhc&t=4397s)</sup>

We go on to the next topic. Only a few minutes are left, so we just make some general comments.

So far we have mostly been talking about continuous symmetries: symmetries whose transformations depend on continuous parameters. There are also discrete symmetries, which by definition are symmetries that have no continuous parameter.

**An internal discrete symmetry.** A simple example is the real scalar theory we considered before,

<a id="eq-17.42"></a>

```math
\mathcal{L} = - \frac{1}{2} \partial_{\mu} \phi \, \partial^{\mu} \phi - \frac{1}{2} m^{2} \phi^{2} - \frac{\lambda}{4 !} \phi^{4} . \qquad \text{(17.42)}
```

All its terms are even in $`\phi`$, so it is invariant under

<a id="eq-17.43"></a>

```math
\phi \to - \phi . \qquad \text{(17.43)}
```

This transformation has no continuous parameter: it is a discrete symmetry. Doing it twice gives back the original field, and so it is often called a **$`Z_{2}`$ symmetry**. It is an internal discrete symmetry; it has nothing to do with spacetime.

**Spacetime discrete symmetries.** There are also discrete symmetries of spacetime. In Minkowski spacetime,

<a id="eq-17.44"></a>

```math
d s^{2} = - d t^{2} + d \vec{x}^{2} , \qquad \text{(17.44)}
```

one has **time reversal**, which transforms only the time, and **parity**, which reverses all the spatial directions:

<a id="eq-17.45"></a>

```math
\begin{aligned} \text{time reversal} \ \mathcal{T} : \qquad ( t , \vec{x} ) &\to ( - t , \vec{x} ) , \\ \text{parity} \ \mathcal{P} : \qquad ( t , \vec{x} ) &\to ( t , - \vec{x} ) . \end{aligned} \qquad \text{(17.45)}
```

One can ask why parity reverses all three directions, and not just one or two. Reversing only the $`x`$ direction is indeed also a discrete symmetry, and so is reversing both the $`x`$ and the $`y`$ direction. But a reflection in two directions is equivalent to a rotation by 180 degrees in that plane; it is part of the continuous symmetries and is not an independent discrete symmetry. And reversing all three directions differs from reversing one direction only by reversing two directions, that is, by a 180-degree rotation. So parity is the only independent discrete symmetry among the spatial reflections.

**Charge conjugation.** Now consider a complex scalar field,

<a id="eq-17.46"></a>

```math
\mathcal{L} = - \frac{1}{2} \partial_{\mu} \phi^{*} \partial^{\mu} \phi - \frac{1}{2} m^{2} | \phi |^{2} - \frac{\lambda}{4 !} | \phi |^{4} . \qquad \text{(17.46)}
```

(On the board, [(17.42)](#eq-17.42) is changed into this by adding the star and the bars.) Here [(17.43)](#eq-17.43) is no longer a discrete symmetry. We can rotate $`\phi`$ by a phase, and if the phase is taken to be $`\pi`$, then $`e^{i \pi} \phi = - \phi`$. So $`\phi \to - \phi`$ is part of the continuous symmetry and no longer an independent discrete symmetry. There is nevertheless another discrete symmetry: one can exchange $`\phi`$ and $`\phi^{*}`$,

<a id="eq-17.47"></a>

```math
\text{charge conjugation} \ \mathcal{C} : \qquad \phi \leftrightarrow \phi^{*} . \qquad \text{(17.47)}
```

This is complex conjugation, and it is often called **charge conjugation**, because, heuristically, one of $`\phi`$, $`\phi^{*}`$ creates the particle and the other creates the antiparticle, and these have opposite charge.

Time reversal is given the symbol $`\mathcal{T}`$, parity the symbol $`\mathcal{P}`$, and charge conjugation the symbol $`\mathcal{C}`$. Altogether they are called the **CPT symmetries**. We stop here.

---

[← Lecture 16 Notes](19a-lecture-16-notes.md) · [Contents](00-contents.md) · [Lecture 17: transcript](20-lecture-17-chiral-and-majorana-spinors.md) · [Lecture 18 Notes →](21a-lecture-18-notes.md)
